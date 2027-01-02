//! Secure environment (secure_env.rs counterpart).
//!
//! `create_secure_environment` seeds one shared secure table from the fixed
//! 39-name native base, then `mark_secure` retargets secure addon chunks to it.
//! Table-valued base entries are shallow-copied. This is not a full `_G` copy
//! or a live overlay; later globals need secure registration or secure file
//! execution to appear in the table. Retail 12.1.5 and Forever keep this
//! strict base; other profiles then receive master's temporary `_G` snapshot
//! (`workarounds::temporary::secure_env_global_snapshot`).

use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val, runtime_error};

use crate::lua_api::methods::registry_get;

const NATIVE_REGISTRATION_FLAG_MODULUS: u8 = 4;
pub const SECURE_ENV_BASE_NAMES_KEY: &str = "__secureenv_base_names";

pub fn secure_env_table(
    state: &mut LuaState,
) -> LuaResult<rilua::vm::gc::arena::GcRef<rilua::vm::table::Table>> {
    match registry_get(state, "__secureenv") {
        Val::Table(table_ref) => Ok(table_ref),
        _ => Err(runtime_error("secure environment not initialized")),
    }
}

pub fn set_secure_env_key_state(state: &mut LuaState, key: &str, value: Val) -> LuaResult<()> {
    let secureenv_ref = secure_env_table(state)?;
    let key_ref = state.gc.intern_string(key.as_bytes());
    let publishes_value = !matches!(value, Val::Nil);
    if let Some(secureenv) = state.gc.tables.get_mut(secureenv_ref) {
        let _ = secureenv.raw_set(Val::Str(key_ref), value, &state.gc.string_arena);
    }
    state.gc.barrier_back(secureenv_ref);
    if publishes_value {
        crate::lua_api::globals::compat_overrides::record_secure_global_publication(state, key)?;
    }
    Ok(())
}

pub fn publish_secure_env_key_if_vacant(
    state: &mut LuaState,
    key: &str,
    value: Val,
) -> LuaResult<bool> {
    let secureenv_ref = secure_env_table(state)?;
    let key_ref = state.gc.intern_string(key.as_bytes());
    let existing = state
        .gc
        .tables
        .get(secureenv_ref)
        .map_or(Val::Nil, |secureenv| {
            secureenv.get_str(key_ref, &state.gc.string_arena)
        });
    if !matches!(existing, Val::Nil) {
        return Ok(false);
    }
    set_secure_env_key_state(state, key, value)?;
    Ok(true)
}

/// Raw-state variant of [`mark_secure`] for callers holding `&mut LuaState`
/// (e.g. inside a `with_state` closure or a `RustFn`).
pub fn mark_secure_state(state: &mut LuaState, func: &rilua::Function) -> LuaResult<()> {
    let secureenv_ref = secure_env_table(state)?;
    let secureenv = rilua::Table::from_gc_ref(secureenv_ref);
    rilua::api::state_set_fenv(state, func, &secureenv)
}

/// Return the two publication destinations for a flag-bearing native entry.
pub const fn native_registration_destinations(flags: u8) -> (bool, bool) {
    match flags % NATIVE_REGISTRATION_FLAG_MODULUS {
        0 => (false, false),
        1 => (true, false),
        2 => (false, true),
        _ => (true, true),
    }
}

pub fn set_secure_env_value_if_present(
    state: &mut LuaState,
    name: &str,
    value: Val,
) -> LuaResult<()> {
    let Val::Table(secureenv_ref) = registry_get(state, "__secureenv") else {
        return Ok(());
    };
    let key_ref = state.gc.intern_string(name.as_bytes());
    let secureenv = rilua::Table::from_gc_ref(secureenv_ref);
    secureenv.raw_set(state, Val::Str(key_ref), value)?;
    state.gc.barrier_back(secureenv_ref);
    Ok(())
}

pub fn register_rust_function_and_secure_copy(
    lua: &mut rilua::Lua,
    name: &str,
    function: rilua::RustFn,
) -> LuaResult<()> {
    LuaApiMut::register_function(lua, name, function)?;
    let value = LuaApiMut::get_global_val(lua, name);
    set_secure_env_value_if_present(lua.state_mut(), name, value)
}

/// Preserve a current dual-publication entry whose native flags are UNKNOWN.
pub fn register_unknown_allowlist_function(
    lua: &mut rilua::Lua,
    name: &str,
    function: rilua::RustFn,
) -> LuaResult<()> {
    register_rust_function_and_secure_copy(lua, name, function)
}
