//! Initialization helpers for the WoW Lua environment.
//!
//! Standalone functions extracted from `env.rs` that are called during
//! `WowLuaEnv::new()` and from event/script dispatch paths.

pub mod api_surface_wrapper;
pub mod bootstrap;
pub mod enums;
pub mod frames;
mod freeze_globals;
pub mod hooked_function;
pub mod registry;
pub mod runtime;

use std::cell::RefCell;
use std::rc::Rc;

use super::state::SimState;
use crate::lua_api::methods::{registry_get, registry_set};
use crate::lua_api::script_helpers::protected_lua_pcall_state;
use crate::lua_api::taint::stamp_addon_taint_state;
use rilua::LuaApiMut;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val, runtime_error};

const ORIGINAL_LOADSTRING_KEY: &str = "__original_loadstring";
const LOADSTRING_TAINT_MARKER: &str = "*** ForceTaint_Strong ***";
const DISABLE_GLOBAL_SLOTS_ENV: &str = "WOW_SIM_DISABLE_GLOBAL_SLOTS";
pub(crate) use runtime::record_addon_time;
pub(crate) use runtime::update_threshold_counters;

/// Opt-in direct global reads only: never invoke getters or inspect/mutate metatables.
pub fn trace_debug_getter_values(lua: &mut rilua::Lua, phase: &str) {
    if std::env::var("WOW_SIM_TRACE_DEBUG_GETTERS").as_deref() != Ok("1") {
        return;
    }
    for name in ["GetCallstackHeight", "GetErrorCallstackHeight"] {
        let value = LuaApiMut::get_global_val(lua, name);
        eprintln!(
            "[DebugGetterTrace] phase={phase} global={name} type={} value={value:?}",
            value.type_name()
        );
    }
}

pub fn finalize_lua_bootstrap(
    lua: &mut rilua::Lua,
    state: &Rc<RefCell<SimState>>,
) -> crate::Result<()> {
    trace_debug_getter_values(lua, "before_final_gc");
    finalize_bootstrap_gc(lua)?;
    trace_debug_getter_values(lua, "after_final_gc");
    // Opt-in until the "overwrite stable global" audit is complete.
    // Blizzard's SharedXMLBase utility files (Mixin / TableUtil /
    // EnumUtil / FunctionUtil / Compat) overwrite existing `_G`
    // entries during addon load; freezing `_G` rejects those writes
    // and breaks the entire addon pipeline. The infrastructure stays
    // available for measurement / selective freezing of known-stable
    // subtrees (Track 3).
    if std::env::var("WOW_SIM_FREEZE_GLOBALS").as_deref() == Ok("1") {
        freeze_globals::freeze_globals_with_live_shadow(lua)?;
    }
    install_global_slots(lua);
    frames::mark_bootstrap_frame_placeholders(state);
    Ok(())
}

/// Walk the Track 1 whitelist against post-bootstrap `_G` and stash the
/// resulting slot vector on `WowLuaAppData`. Runs after
/// `freeze_globals_with_live_shadow` so the captured values include any
/// post-freeze shadow bootstrapping, but before addon load so the
/// captured snapshot is the canonical pre-addon state.
fn install_global_slots(lua: &mut rilua::Lua) {
    install_global_slots_from_env(lua, std::env::var(DISABLE_GLOBAL_SLOTS_ENV).ok().as_deref());
}

pub fn install_global_slots_from_env(lua: &mut rilua::Lua, env_value: Option<&str>) {
    if global_slots_disabled_from_env(env_value) {
        return;
    }
    use super::env::WowLuaAppData;
    use super::global_slots;
    use rilua::LuaApiMut;
    let slots = global_slots::install(lua.state_mut());
    let app = lua
        .state_mut()
        .app_data_mut::<WowLuaAppData>()
        .expect("WowLuaEnv rilua app_data should always exist");
    app.global_slots = Some(slots);
}

pub fn global_slots_disabled_from_env(value: Option<&str>) -> bool {
    value == Some("1")
}

/// Run a full collection to drop bootstrap transients, then re-enable
/// the incremental collector. Called at the end of `init_lua_state`
/// (and should be called again by the binary after addon loading, with
/// a matching `gc_stop` before the addon loads).
fn finalize_bootstrap_gc(lua: &mut rilua::Lua) -> crate::Result<()> {
    use rilua::LuaApiMut;
    lua.gc_collect()?;
    lua.gc_restart();
    Ok(())
}

/// Enable Elune taint tracking and wrap loadstring as secure.
pub fn enable_taint_and_wrap_loadstring(lua: &mut rilua::Lua) -> crate::Result<()> {
    super::taint::enable_taint_mode(lua);
    let original_loadstring = LuaApiMut::get_global_val(lua, "loadstring");
    if matches!(original_loadstring, Val::Function(_)) {
        let state = lua.state_mut();
        registry_set(state, ORIGINAL_LOADSTRING_KEY, original_loadstring);
        LuaApiMut::set_global_val(lua, "loadstring_untainted", original_loadstring)?;
    }
    LuaApiMut::register_function(lua, "loadstring", tainting_loadstring)?;
    Ok(())
}

pub fn publish_retail_secure_template_method_binder(lua: &mut rilua::Lua) -> LuaResult<()> {
    if !crate::client_profile::has_secure_publication_table() {
        return Ok(());
    }

    // Secure template factories use this simulator helper; it is not a native base name.
    let binder = LuaApiMut::get_global_val(lua, "__wow_bind_xml_method");
    if !matches!(binder, Val::Function(_)) {
        return Err(runtime_error(
            "secure template method binder is missing from ordinary globals",
        ));
    }
    super::globals::security::set_secure_env_key_state(
        lua.state_mut(),
        "__wow_bind_xml_method",
        binder,
    )?;
    Ok(())
}

pub fn publish_unknown_bootstrap_globals(lua: &mut rilua::Lua) -> crate::Result<()> {
    // UNKNOWN (R88k.7): retain existing secure bootstrap values where no Retail native entry replaces them. Evidence: pr46-49-decomp-answers.md, sections R88k.7.
    let names: &[&str] = if crate::client_profile::ACTIVE.uses_retail_model() {
        &["CreateAndInitFromMixin"]
    } else {
        &["Mixin", "CreateFromMixins", "CreateAndInitFromMixin"]
    };
    for name in names {
        let value = LuaApiMut::get_global_val(lua, name);
        super::globals::security::set_secure_env_key_state(lua.state_mut(), name, value)?;
    }
    Ok(())
}

fn tainting_loadstring(state: &mut LuaState) -> LuaResult<u32> {
    let original = registry_get(state, ORIGINAL_LOADSTRING_KEY);
    if !matches!(original, Val::Function(_)) {
        return Err(runtime_error(
            "loadstring wrapper missing original implementation",
        ));
    }
    let args = loadstring_args(state);
    let should_taint = !rilua::api::state_is_secure(state);
    let results = protected_lua_pcall_state(state, original, &args)
        .map_err(|error| runtime_error(format!("loadstring wrapper failed: {error}")))?;
    // Taint belongs to the compiled closure, not code in its replaceable environment.
    if should_taint && let Some(Val::Function(func_ref)) = results.first().copied() {
        let func = rilua::Function::from_gc_ref(func_ref);
        stamp_addon_taint_state(state, &func, LOADSTRING_TAINT_MARKER)?;
    }
    let count = results.len() as u32;
    for value in results {
        state.push(value);
    }
    Ok(count)
}

fn loadstring_args(state: &mut LuaState) -> Vec<Val> {
    let mut args: Vec<_> = (state.base..state.top)
        .map(|index| state.stack_get(index))
        .collect();
    if let Some(source) = args.first_mut()
        && let Some(stripped) = strip_utf8_bom(state, *source)
    {
        *source = stripped;
    }
    args
}

/// WoW's luaL_loadbuffer skips a leading UTF-8 BOM (3.3.5a lauxlib; Retail
/// 12.1.5 observation in Meorawr/elune#11).
fn strip_utf8_bom(state: &mut LuaState, source: Val) -> Option<Val> {
    let Val::Str(source_ref) = source else {
        return None;
    };
    let rest = state
        .gc
        .string_arena
        .get(source_ref)?
        .data()
        .strip_prefix(b"\xEF\xBB\xBF")?
        .to_vec();
    Some(Val::Str(state.gc.intern_string(&rest)))
}

/// WM105 §7: `forceinsecure()` installs the literal `*** TaintForced ***`
/// source, not an empty one, so the aura gate still denies a forced caller.
const FORCED_TAINT_SOURCE: &str = "*** TaintForced ***";

pub fn forceinsecure(state: &mut LuaState) -> LuaResult<u32> {
    taint_calling_frame(state, FORCED_TAINT_SOURCE);
    Ok(0)
}

fn taint_calling_frame(state: &mut LuaState, taint: &str) {
    // The frame of the native too: its caller takes the taint that the call leaves.
    let taint = rilua::vm::callinfo::TaintName::from(taint);
    let target = state.ci.saturating_sub(1);
    for frame in &mut state.call_stack[target..=state.ci] {
        frame.set_taint(Some(taint.clone()));
    }
}

/// Remove the names of the Lua base libraries that no native client has in either
/// environment (answers 344 and 374). It runs before the first copy of `_G`, so the
/// secure environment does not get them. The native lists of Wrath are UNKNOWN:
/// `remove_wrath_sandbox_globals` keeps its rule.
pub fn remove_non_native_base_names(lua: &mut rilua::Lua) -> crate::Result<()> {
    if is_wrath() {
        return Ok(());
    }
    lua.exec(
        r#"
        dofile, loadfile, load, require, package, module = nil
        string.dump = nil
        math.randomseed = nil
        "#,
    )?;
    Ok(())
}

/// Remove `io` and `os`: no native client has them (answer 374). The bootstrap reads
/// `os.date` and `os.difftime`, so it runs after the bootstrap and before the copies of
/// `_G`. The native lists of Wrath are UNKNOWN.
pub fn remove_host_libraries(lua: &mut rilua::Lua) -> crate::Result<()> {
    if !is_wrath() {
        lua.exec("io, os = nil")?;
    }
    Ok(())
}

fn is_wrath() -> bool {
    crate::client_profile::ACTIVE == crate::client_profile::ClientProfile::Wrath
}

/// Take the file and module loaders, `string.dump` and `math.randomseed` from `_G`
/// of Wrath. It runs after the secure snapshot, which keeps them.
///
/// Covered by `tests/sandbox_dangerous_globals.rs`.
pub fn remove_wrath_sandbox_globals(lua: &mut rilua::Lua) -> crate::Result<()> {
    if !is_wrath() {
        return Ok(());
    }
    // `string` and `math` are shared with the secure environment: replace them in
    // `_G` with copies instead of clearing the fields.
    lua.exec(
        r#"
        dofile, loadfile, require = nil
        local function copyWithout(library, name)
            local copy = {}
            for key, value in pairs(library) do copy[key] = value end
            copy[name] = nil
            return copy
        end
        rawset(_G, "string", copyWithout(string, "dump"))
        rawset(_G, "math", copyWithout(math, "randomseed"))
        "#,
    )?;
    sync_string_metatable_to_global_string(lua)?;
    Ok(())
}

pub fn sync_string_metatable_to_global_string(lua: &mut rilua::Lua) -> crate::Result<()> {
    lua.exec(
        r#"
        if type(string) == "table" then
            local string_meta = debug.getmetatable("")
            if type(string_meta) == "table" then
                string_meta.__index = string
            end
        end
        "#,
    )?;
    Ok(())
}
