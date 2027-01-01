use crate::addon_enable_state::save_local_addon_enable_overrides;
use crate::lua_api::AddonEnableSnapshot;
use crate::lua_api::globals::real::stdlib_arguments::usage_error;
use crate::lua_api::methods::{
    borrow_state, borrow_state_mut, create_string, create_table, registry_get, registry_set,
    val_to_string,
};
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
use crate::lua_bridge::TableBuilder;
use crate::lua_bridge::{stack_val, table_set_rust_fn_static};
use rilua::{LuaResult, Val, vm::state::LuaState};
use std::path::{Path, PathBuf};

#[path = "c_addons_characters.rs"]
pub(crate) mod c_addons_characters;
#[path = "c_addons_missing.rs"]
pub mod c_addons_missing;
#[path = "c_addons_registration.rs"]
pub mod c_addons_registration;
#[path = "c_addons_runtime.rs"]
pub mod c_addons_runtime;

use c_addons_characters::{Characters, enable_state, set_enabled};

const ADDON_VERSION_CHECK_KEY: &str = "__addon_version_check_enabled";
pub const GAME_RUNTIME_FOUNDATIONS: &[&str] = &[
    // Blizzard_SharedXMLBase's TOC depends on Blizzard_ScriptErrors; unless it
    // loads first, the recursive dependency walk re-enters the foundation
    // chain mid-SharedXMLBase and runs Blizzard_SharedXML before
    // SharedXMLBase's own files (FlagsUtil, MathUtil, CallbackRegistry).
    "Blizzard_ScriptErrors",
    "Blizzard_SharedXMLBase",
    "Blizzard_Menu",
    "Blizzard_SharedXML",
    "Blizzard_SharedXMLGame",
    "Blizzard_FrameXMLBase",
    "Blizzard_UIPanelTemplates",
    "Blizzard_FrameXMLUtil",
];
pub const GLUE_RUNTIME_FOUNDATIONS: &[&str] = &[
    "Blizzard_GlueXMLBase",
    "Blizzard_GlueParent",
    "Blizzard_GlueMenuFrame",
    "Blizzard_GlueXML",
];

pub fn register_addon_actions_blocked(state: &mut LuaState) {
    let blocked = create_table(state);
    let key_ref = state.gc.intern_string(b"ADDON_ACTIONS_BLOCKED");
    let global_ref = state.global;
    if let Some(global) = state.gc.tables.get_mut(global_ref) {
        let _ = global.raw_set(Val::Str(key_ref), blocked, &state.gc.string_arena);
    }
    state.gc.barrier_back(global_ref);
}

// ── Addon query helpers ───────────────────────────────────────────────────────

pub fn addon_index_from_value(state: &LuaState, addon: Val) -> Option<usize> {
    match addon {
        Val::Num(index) if index.is_finite() && index.fract() == 0.0 && index >= 1.0 => {
            Some(index as usize - 1)
        }
        Val::Str(_) => {
            let name = val_to_string(state, addon)?;
            let sim = borrow_state(state).ok()?;
            sim.addons.iter().position(|a| a.folder_name == name)
        }
        _ => None,
    }
}

pub fn addon_name_from_value(state: &LuaState, addon: Val) -> Option<String> {
    match addon {
        Val::Str(_) => val_to_string(state, addon),
        other => {
            let index = addon_index_from_value(state, other)?;
            let sim = borrow_state(state).ok()?;
            sim.addons.get(index).map(|a| a.folder_name.clone())
        }
    }
}

fn with_addon<R>(
    state: &LuaState,
    addon: Val,
    f: impl FnOnce(&crate::lua_api::AddonInfo) -> R,
) -> Option<R> {
    let index = addon_index_from_value(state, addon)?;
    let sim = borrow_state(state).ok()?;
    sim.addons.get(index).map(f)
}

/// The TOC keys that the client keeps for `GetAddOnMetadata`, with all `X-` keys
/// (clean-room answer 413, part 4: VERIFIED for Retail, INFERRED for the others).
const METADATA_FIELDS: [&str; 11] = [
    "Title",
    "Notes",
    "Author",
    "Version",
    "IconTexture",
    "IconAtlas",
    "AddonCompartmentFunc",
    "AddonCompartmentFuncOnEnter",
    "AddonCompartmentFuncOnLeave",
    "Category",
    "Group",
];

fn is_metadata_field(field: &str) -> bool {
    let is_custom = field
        .get(..2)
        .is_some_and(|prefix| prefix.eq_ignore_ascii_case("X-"));
    is_custom
        || METADATA_FIELDS
            .iter()
            .any(|known| known.eq_ignore_ascii_case(field))
}

fn addon_metadata(addon: &crate::lua_api::AddonInfo, field: &str) -> Option<String> {
    if !is_metadata_field(field) {
        return None;
    }
    if field.eq_ignore_ascii_case("Group") {
        // VERIFIED (`AddonList.lua:450`): each addon has a group, which its TOC can replace.
        // Not modeled: the client joins addons with similar names and dependencies.
        let group = find_addon_metadata(addon, field);
        return group.or_else(|| Some(addon.folder_name.clone()));
    }
    if field.eq_ignore_ascii_case("Title") {
        return Some(addon.title.clone());
    }
    if field.eq_ignore_ascii_case("Notes") {
        return (!addon.notes.is_empty()).then(|| addon.notes.clone());
    }
    find_addon_metadata(addon, field)
}

fn find_addon_metadata(addon: &crate::lua_api::AddonInfo, field: &str) -> Option<String> {
    addon.metadata.get_ignore_ascii_case(field).cloned()
}

pub fn push_addon_info(state: &mut LuaState, addon: &crate::lua_api::AddonInfo) -> u32 {
    let folder_name = create_string(state, &addon.folder_name);
    let title = create_string(state, &addon.title);
    let notes = (!addon.notes.is_empty()).then(|| create_string(state, &addon.notes));
    let reason = (!addon.enabled).then(|| create_string(state, "DISABLED"));
    let security = addon_security_status(addon);
    let security = create_string(state, &security);
    state.push(folder_name);
    state.push(title);
    if addon.notes.is_empty() {
        state.push(Val::Nil);
    } else {
        state.push(notes.unwrap_or(Val::Nil));
    }
    state.push(Val::Bool(addon.enabled));
    state.push(reason.unwrap_or(Val::Nil));
    state.push(security);
    6
}

fn registry_bool(state: &mut LuaState, key: &'static str) -> bool {
    matches!(registry_get(state, key), Val::Bool(true))
}

fn set_registry_bool(state: &mut LuaState, key: &'static str, value: bool) {
    registry_set(state, key, Val::Bool(value));
}

pub fn addon_folder_ignoring_case(bases: &[PathBuf], requested: &str) -> Option<String> {
    bases
        .iter()
        .filter_map(|base| std::fs::read_dir(base).ok())
        .flatten()
        .filter_map(|entry| entry.ok()?.file_name().into_string().ok())
        .find(|name| name.eq_ignore_ascii_case(requested))
}

pub fn runtime_toc_matches_profile_and_screen(
    tocs: &crate::toc::TocCache,
    toc_path: &Path,
    screen: Option<crate::screen::ScreenKind>,
) -> bool {
    let Ok(toc) = tocs.get(toc_path) else {
        return false;
    };
    !toc.is_ptr_only()
        && !toc.is_game_type_restricted()
        && screen.is_none_or(|screen| toc.allows_screen(screen))
}

// ── C_AddOns function implementations ────────────────────────────────────────

pub fn c_addons_get_addon_local_table(state: &mut LuaState) -> LuaResult<u32> {
    // Authenticate before selector parsing; VM revocation and caller taint remain intact.
    let addon = rilua::table_security::unwrap_secret(state, stack_val(state, 1))?;
    let name = addon_name_from_value(state, addon).ok_or_else(|| {
        rilua::runtime_error("C_AddOns.GetAddOnLocalTable requires an addon name or index")
    })?;
    let namespace = super::c_addons_local_table::get_namespace(state, &name)?;
    state.push(namespace);
    Ok(1)
}

pub fn c_addons_get_num_addons(state: &mut LuaState) -> LuaResult<u32> {
    let count = borrow_state(state)?.addons.len() as f64;
    state.push(Val::Num(count));
    Ok(1)
}

pub fn c_addons_is_addon_loaded(state: &mut LuaState) -> LuaResult<u32> {
    let addon_name = addon_name_from_value(state, stack_val(state, 1)).unwrap_or_default();
    let (loaded_or_loading, loaded) = if addon_name.is_empty() {
        (false, false)
    } else {
        let sim = borrow_state(state)?;
        let loaded = sim
            .addons
            .iter()
            .find(|addon| addon.folder_name == addon_name)
            .map(|addon| addon.is_loaded())
            .unwrap_or(false);
        let loading = sim.is_addon_loading(&addon_name);
        (loaded || loading, loaded)
    };
    state.push(Val::Bool(loaded_or_loading));
    state.push(Val::Bool(loaded));
    Ok(2)
}

pub fn c_addons_is_addon_load_on_demand(state: &mut LuaState) -> LuaResult<u32> {
    let lod = with_addon(state, stack_val(state, 1), |a| a.load_on_demand).unwrap_or(false);
    state.push(Val::Bool(lod));
    Ok(1)
}

/// `GetAddOnEnableState(addon, character)`.
pub fn c_addons_get_addon_enable_state(state: &mut LuaState) -> LuaResult<u32> {
    let addon = addon_index_from_value(state, stack_val(state, 1));
    let enabled = {
        let sim = borrow_state(state)?;
        let characters = Characters::from_argument(state, &sim, 2);
        addon.map_or(0, |addon| enable_state(&sim, addon, &characters))
    };
    state.push(Val::Num(enabled.into()));
    Ok(1)
}

pub fn c_addons_enable_addon(state: &mut LuaState) -> LuaResult<u32> {
    set_addon_enabled(state, true)
}

pub fn c_addons_disable_addon(state: &mut LuaState) -> LuaResult<u32> {
    set_addon_enabled(state, false)
}

/// `EnableAddOn(addon, character)` and `DisableAddOn(addon, character)`.
fn set_addon_enabled(state: &mut LuaState, enabled: bool) -> LuaResult<u32> {
    let addon = addon_index_from_value(state, stack_val(state, 1));
    let characters = Characters::from_argument(state, &*borrow_state(state)?, 2);
    set_enabled(&mut *borrow_state_mut(state)?, addon, &characters, enabled);
    Ok(0)
}

pub fn c_addons_enable_all_addons(state: &mut LuaState) -> LuaResult<u32> {
    set_all_addons_enabled(state, true)
}

pub fn c_addons_disable_all_addons(state: &mut LuaState) -> LuaResult<u32> {
    set_all_addons_enabled(state, false)
}

/// `EnableAllAddOns(character)` and `DisableAllAddOns(character)`.
fn set_all_addons_enabled(state: &mut LuaState, enabled: bool) -> LuaResult<u32> {
    let characters = Characters::from_argument(state, &*borrow_state(state)?, 1);
    let mut sim = borrow_state_mut(state)?;
    let addons = 0..sim.addons.len();
    set_enabled(&mut sim, addons, &characters, enabled);
    Ok(0)
}

pub fn c_addons_save_addons(state: &mut LuaState) -> LuaResult<u32> {
    let version_check_enabled = registry_bool(state, ADDON_VERSION_CHECK_KEY);
    let mut sim = borrow_state_mut(state)?;
    sim.addon_saved_enable_state = Some(AddonEnableSnapshot::from_addons(&sim.addons));
    sim.addon_saved_version_check_enabled = Some(version_check_enabled);
    sim.other_character_addons.save();
    if let Err(error) = save_local_addon_enable_overrides(&sim.session_wtf_path, &sim.addons) {
        eprintln!("[C_AddOns] failed to save local AddOns.txt: {error}");
    }
    Ok(0)
}

pub fn c_addons_reset_addons(state: &mut LuaState) -> LuaResult<u32> {
    let saved_version_check_enabled = {
        let mut sim = borrow_state_mut(state)?;
        sim.other_character_addons.reset();
        if let Some(snapshot) = sim.addon_saved_enable_state.clone() {
            for addon in &mut sim.addons {
                if let Some(saved_enabled) = snapshot.saved_enabled(&addon.folder_name) {
                    addon.enabled = saved_enabled;
                }
            }
        }
        sim.addon_saved_version_check_enabled
    };
    if let Some(enabled) = saved_version_check_enabled {
        set_registry_bool(state, ADDON_VERSION_CHECK_KEY, enabled);
    }
    Ok(0)
}

/// VERIFIED (answer 647, C): each choice of the character gets its saved state again, also an enabled one.
/// INFERRED: an add-on without a saved choice has the default state, enabled.
pub fn c_addons_reset_disabled(state: &mut LuaState) -> LuaResult<u32> {
    let mut sim = borrow_state_mut(state)?;
    sim.other_character_addons.reset();
    if let Some(snapshot) = sim.addon_saved_enable_state.clone() {
        for addon in &mut sim.addons {
            addon.enabled = snapshot.saved_enabled(&addon.folder_name).unwrap_or(true);
        }
    }
    Ok(0)
}

pub fn c_addons_has_load_error(state: &mut LuaState) -> LuaResult<u32> {
    let name = addon_name_from_value(state, stack_val(state, 1));
    let failed = name.is_some_and(|name| {
        borrow_state(state).is_ok_and(|host| host.addon_initialization_failures.contains_key(&name))
    });
    state.push(Val::Bool(failed));
    Ok(1)
}

pub fn c_addons_interface_version(state: &mut LuaState) -> LuaResult<u32> {
    let metadata = with_addon(state, stack_val(state, 1), |addon| {
        find_addon_metadata(addon, "Interface")
    })
    .flatten();
    let version = metadata.as_deref().map_or(0, select_interface_version);
    state.push(Val::Num(f64::from(version)));
    Ok(1)
}

fn select_interface_version(value: &str) -> u32 {
    let active = crate::client_profile::ACTIVE_INTERFACE_VERSION;
    value
        .split(|c: char| c == ',' || c.is_whitespace())
        .filter_map(|part| part.parse::<u32>().ok())
        .filter(|version| *version <= active)
        .max()
        .unwrap_or(0)
}

/// The usage text is VERIFIED for Retail and INFERRED for the others (clean-room answer 413, part 4).
pub fn c_addons_get_addon_metadata(state: &mut LuaState) -> LuaResult<u32> {
    let usage = "Usage: local value = C_AddOns.GetAddOnMetadata(name, variable)";
    for index in [1, 2] {
        if !matches!(stack_val(state, index), Val::Str(_) | Val::Num(_)) {
            return Err(usage_error(state, index, usage));
        }
    }
    let field = val_to_string(state, stack_val(state, 2)).unwrap_or_default();
    let value = with_addon(state, stack_val(state, 1), |a| addon_metadata(a, &field)).flatten();
    match value {
        Some(v) => {
            let v = create_string(state, &v);
            state.push(v);
        }
        None => state.push(Val::Nil),
    }
    Ok(1)
}

pub fn c_addons_get_addon_name(state: &mut LuaState) -> LuaResult<u32> {
    match with_addon(state, stack_val(state, 1), |a| a.folder_name.clone()) {
        Some(name) => {
            let v = create_string(state, &name);
            state.push(v);
        }
        None => state.push(Val::Nil),
    }
    Ok(1)
}

pub fn c_addons_get_addon_title(state: &mut LuaState) -> LuaResult<u32> {
    match with_addon(state, stack_val(state, 1), |a| a.title.clone()) {
        Some(title) => {
            let v = create_string(state, &title);
            state.push(v);
        }
        None => state.push(Val::Nil),
    }
    Ok(1)
}

pub fn c_addons_get_addon_notes(state: &mut LuaState) -> LuaResult<u32> {
    match with_addon(state, stack_val(state, 1), |a| a.notes.clone()).filter(|n| !n.is_empty()) {
        Some(notes) => {
            let v = create_string(state, &notes);
            state.push(v);
        }
        None => state.push(Val::Nil),
    }
    Ok(1)
}

pub fn c_addons_get_addon_security(state: &mut LuaState) -> LuaResult<u32> {
    let security = with_addon(state, stack_val(state, 1), addon_security_status)
        .unwrap_or_else(|| "INSECURE".to_string());
    let v = create_string(state, &security);
    state.push(v);
    Ok(1)
}

fn addon_security_status(addon: &crate::lua_api::AddonInfo) -> String {
    if let Some(security) = &addon.security {
        return security.clone();
    }

    if addon_is_secure_by_default(addon) {
        "SECURE".to_string()
    } else {
        "INSECURE".to_string()
    }
}

fn addon_is_secure_by_default(addon: &crate::lua_api::AddonInfo) -> bool {
    addon.folder_name == "__BuiltIn"
        || crate::blizzard_ui_sync::is_builtin_addon_folder(&addon.folder_name)
}

/// `C_AddOns.GetAddOnDependencies(indexOrName) → ...string`
///
/// Returns one return value per declared dependency from the addon's TOC
/// (variadic, NOT a table). Used by the addon list to walk LOD readiness
/// and to render the dependency line in the addon tooltip. Unknown addon
/// or empty deps → no return values (nothing pushed).
pub fn c_addons_get_addon_dependencies(state: &mut LuaState) -> LuaResult<u32> {
    let deps =
        with_addon(state, stack_val(state, 1), |a| a.dependencies.clone()).unwrap_or_default();
    for dep in &deps {
        let val = create_string(state, dep);
        state.push(val);
    }
    Ok(deps.len() as u32)
}

/// `AddOnsDocumentation.lua` of each client except Wrath, which has no documentation (variadic dependencies).
#[cfg(any(modern_retail_api, classic_client_api))]
pub fn c_addons_get_optional_dependencies(state: &mut LuaState) -> LuaResult<u32> {
    let Some(directory) =
        with_addon(state, stack_val(state, 1), |addon| addon.addon_dir.clone()).flatten()
    else {
        return Ok(0);
    };
    let Some(path) = crate::loader::find_toc_file(&directory) else {
        return Ok(0);
    };
    let cache = borrow_state(state)?.toc_cache();
    let toc = cache
        .get(&path)
        .map_err(|error| rilua::runtime_error(format!("read addon TOC: {error}")))?;
    let deps = toc.optional_deps();
    for dep in &deps {
        let value = create_string(state, dep);
        state.push(value);
    }
    Ok(deps.len() as u32)
}

/// `C_AddOns.IsAddOnDefaultEnabled(indexOrName) → bool`
///
/// Returns the addon's factory-default enabled state — `true` unless its TOC
/// declares `## DefaultState: disabled`. Used by the addon list's right-click
/// "Reset to Default" path to decide whether to enable or disable on reset.
/// Unknown addon → `false`.
pub fn c_addons_is_addon_default_enabled(state: &mut LuaState) -> LuaResult<u32> {
    let default_enabled =
        with_addon(state, stack_val(state, 1), |a| a.default_enabled).unwrap_or(false);
    state.push(Val::Bool(default_enabled));
    Ok(1)
}

pub fn c_addons_get_scripts_disallowed_for_beta(state: &mut LuaState) -> LuaResult<u32> {
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    let disallowed = borrow_state(state)?.scripts_disallowed_for_beta;
    #[cfg(not(any(feature = "retail-12-1-5", feature = "client-wowforever")))]
    let disallowed = false;
    state.push(Val::Bool(disallowed));
    Ok(1)
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    builder.set_function(
        "SetScriptsDisallowedForBeta",
        set_scripts_disallowed_for_beta,
    )
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn set_scripts_disallowed_for_beta(state: &mut LuaState) -> LuaResult<u32> {
    let Val::Bool(disallowed) = stack_val(state, 1) else {
        return Err(rilua::runtime_error(
            "A_Admin.SetScriptsDisallowedForBeta: expected a boolean",
        ));
    };
    borrow_state_mut(state)?.scripts_disallowed_for_beta = disallowed;
    Ok(0)
}

pub fn c_addons_is_addon_version_check_enabled(state: &mut LuaState) -> LuaResult<u32> {
    let enabled = registry_bool(state, ADDON_VERSION_CHECK_KEY);
    state.push(Val::Bool(enabled));
    Ok(1)
}

pub fn c_addons_set_addon_version_check(state: &mut LuaState) -> LuaResult<u32> {
    set_registry_bool(
        state,
        ADDON_VERSION_CHECK_KEY,
        !matches!(stack_val(state, 1), Val::Nil | Val::Bool(false)),
    );
    Ok(0)
}

pub fn registered_load_with_enabled(
    state: &LuaState,
    addon_name: &str,
    include_registered_load_with: bool,
) -> Option<bool> {
    if !include_registered_load_with {
        return None;
    }
    borrow_state(state).ok().and_then(|sim| {
        sim.registered_load_with
            .iter()
            .find(|registration| registration.addon_name == addon_name)
            .map(|registration| registration.enabled)
    })
}

pub fn addon_request_state(state: &LuaState, addon_name: &str) -> (Option<bool>, bool) {
    let Ok(sim) = borrow_state(state) else {
        return (None, false);
    };
    let addon = sim
        .addons
        .iter()
        .find(|addon| addon.folder_name == addon_name);
    let loaded_or_loading = addon
        .is_some_and(|addon| addon.is_loaded_in_environment(addon.use_secure_env))
        || sim.is_addon_loading(addon_name);
    (addon.map(|addon| addon.enabled), loaded_or_loading)
}

/// `true` iff the addon is registered AND its `enabled` flag is false.
/// Unregistered addons are not considered disabled — `LoadAddOn` will
/// fall through to `MISSING` (or auto-register at load time).
pub fn addon_is_disabled(state: &LuaState, addon_name: &str) -> bool {
    let Ok(sim) = borrow_state(state) else {
        return false;
    };
    sim.addons
        .iter()
        .find(|addon| addon.folder_name == addon_name)
        .is_some_and(|addon| !addon.enabled)
}

pub fn addon_is_enabled(state: &LuaState, addon_name: &str) -> bool {
    let Ok(sim) = borrow_state(state) else {
        return false;
    };
    if let Some(addon) = sim
        .addons
        .iter()
        .find(|addon| addon.folder_name == addon_name)
    {
        return addon.enabled;
    }
    sim.registered_load_with
        .iter()
        .find(|registration| registration.addon_name == addon_name)
        .is_some_and(|registration| registration.enabled)
}

pub fn push_load_result(
    state: &mut LuaState,
    success: bool,
    error_msg: Option<&str>,
) -> LuaResult<u32> {
    state.push(Val::Bool(success));
    match error_msg {
        Some(msg) => {
            let msg_val = create_string(state, msg);
            state.push(msg_val);
        }
        None => state.push(Val::Nil),
    }
    Ok(2)
}
