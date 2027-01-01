use super::helpers::set_global_val;
use crate::lua_api::methods::borrow_state;
use crate::lua_api::methods::create_string;
use crate::lua_api::methods::create_table;
use crate::lua_api::methods::val_to_string;
use crate::lua_bridge::{stack_val, table_set_rust_fn_static};
use rilua::{LuaResult, Val, vm::state::LuaState};
pub(super) use sim_loading::c_api::c_addons::GAME_RUNTIME_FOUNDATIONS;
pub(super) use sim_loading::c_api::c_addons::GLUE_RUNTIME_FOUNDATIONS;
use sim_loading::c_api::c_addons::addon_folder_ignoring_case;
use sim_loading::c_api::c_addons::addon_index_from_value;
pub(super) use sim_loading::c_api::c_addons::addon_is_disabled;
pub(super) use sim_loading::c_api::c_addons::addon_is_enabled;
use sim_loading::c_api::c_addons::addon_name_from_value;
use sim_loading::c_api::c_addons::addon_request_state;
use sim_loading::c_api::c_addons::c_addons_disable_addon;
use sim_loading::c_api::c_addons::c_addons_disable_all_addons;
use sim_loading::c_api::c_addons::c_addons_enable_addon;
use sim_loading::c_api::c_addons::c_addons_enable_all_addons;
use sim_loading::c_api::c_addons::c_addons_get_addon_dependencies;
use sim_loading::c_api::c_addons::c_addons_get_addon_enable_state;
use sim_loading::c_api::c_addons::c_addons_get_addon_local_table;
use sim_loading::c_api::c_addons::c_addons_get_addon_metadata;
use sim_loading::c_api::c_addons::c_addons_get_addon_name;
use sim_loading::c_api::c_addons::c_addons_get_addon_notes;
use sim_loading::c_api::c_addons::c_addons_get_addon_security;
use sim_loading::c_api::c_addons::c_addons_get_addon_title;
use sim_loading::c_api::c_addons::c_addons_get_num_addons;
#[cfg(any(modern_retail_api, classic_client_api))]
use sim_loading::c_api::c_addons::c_addons_get_optional_dependencies;
use sim_loading::c_api::c_addons::c_addons_get_scripts_disallowed_for_beta;
use sim_loading::c_api::c_addons::c_addons_has_load_error;
use sim_loading::c_api::c_addons::c_addons_interface_version;
use sim_loading::c_api::c_addons::c_addons_is_addon_default_enabled;
use sim_loading::c_api::c_addons::c_addons_is_addon_load_on_demand;
use sim_loading::c_api::c_addons::c_addons_is_addon_loaded;
use sim_loading::c_api::c_addons::c_addons_is_addon_version_check_enabled;
use sim_loading::c_api::c_addons::c_addons_reset_addons;
use sim_loading::c_api::c_addons::c_addons_reset_disabled;
use sim_loading::c_api::c_addons::c_addons_save_addons;
use sim_loading::c_api::c_addons::c_addons_set_addon_version_check;
use sim_loading::c_api::c_addons::push_addon_info;
use sim_loading::c_api::c_addons::push_load_result;
use sim_loading::c_api::c_addons::register_addon_actions_blocked;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub(crate) use sim_loading::c_api::c_addons::register_admin;
use sim_loading::c_api::c_addons::registered_load_with_enabled;
use sim_loading::c_api::c_addons::runtime_toc_matches_profile_and_screen;
use std::path::PathBuf;
#[path = "c_addons_missing.rs"]
mod c_addons_missing;
#[path = "c_addons_registration.rs"]
mod c_addons_registration;
#[path = "c_addons_runtime.rs"]
mod c_addons_runtime;

// ── C_AddOns registration ─────────────────────────────────────────────────────

pub(crate) fn load_startup_addon_followers(env: &crate::lua_api::LoaderEnv<'_>, target: &str) {
    if let Err(error) = env.with_state(|state| {
        c_addons_runtime::load_with_followers(state, env, target);
        Ok::<(), crate::Error>(())
    }) {
        tracing::warn!("Cannot submit LoadWith followers for {target}: {error}");
    }
}

pub fn register_c_addons(state: &mut LuaState) -> LuaResult<()> {
    let c_addons = create_table(state);
    let Val::Table(c_addons_ref) = c_addons else {
        unreachable!("create_table must return a table");
    };
    c_addons_registration::register_c_addons_methods(state, c_addons_ref)?;
    set_global_val(state, "C_AddOns", c_addons);
    Ok(())
}

pub fn register_legacy_addon_globals(state: &mut LuaState) -> LuaResult<()> {
    table_set_rust_fn_static(
        state,
        state.global,
        "GetAddOnMetadata",
        c_addons_get_addon_metadata,
    )?;
    // 10.2.0 moved these queries/actions to C_AddOns. Classic retains them.
    let retail = matches!(
        crate::client_profile::ACTIVE,
        crate::client_profile::ClientProfile::Retail | crate::client_profile::ClientProfile::Ptr
    );
    if !retail {
        register_legacy_addon_fns(state)?;
    }
    if crate::client_profile::ACTIVE == crate::client_profile::ClientProfile::Wrath {
        // Original 12340 StaticPopup acceptance disables the selected addon before ReloadUI.
        table_set_rust_fn_static(state, state.global, "DisableAddOn", c_addons_disable_addon)?;
    }
    register_addon_actions_blocked(state);
    Ok(())
}

fn register_legacy_addon_fns(state: &mut LuaState) -> LuaResult<()> {
    table_set_rust_fn_static(state, state.global, "GetNumAddOns", c_addons_get_num_addons)?;
    table_set_rust_fn_static(
        state,
        state.global,
        "IsAddOnLoaded",
        c_addons_is_addon_loaded,
    )?;
    table_set_rust_fn_static(
        state,
        state.global,
        "IsAddOnLoadOnDemand",
        c_addons_is_addon_load_on_demand,
    )?;
    table_set_rust_fn_static(state, state.global, "LoadAddOn", c_addons_load_addon)?;
    Ok(())
}

// ── Addon existence / TOC ─────────────────────────────────────────────────────

fn default_runtime_addon_bases() -> Vec<PathBuf> {
    let root = PathBuf::from(env!("WOW_UI_SIM_SOURCE_ROOT"));
    vec![
        crate::client_profile::blizzard_ui_addons_dir_under(&root),
        root.join("Interface/AddOns"),
        root.join("Interface/TestAddOns"),
    ]
}

pub(super) fn find_runtime_addon_toc(state: &LuaState, addon_name: &str) -> Option<PathBuf> {
    let screen = borrow_state(state).ok()?.screen_kind;
    find_runtime_addon_toc_for_screen(state, addon_name, Some(screen))
}

pub(super) fn find_runtime_addon_toc_ignoring_screen(
    state: &LuaState,
    addon_name: &str,
) -> Option<PathBuf> {
    find_runtime_addon_toc_for_screen(state, addon_name, None)
}

fn find_runtime_addon_toc_for_screen(
    state: &LuaState,
    addon_name: &str,
    screen: Option<crate::screen::ScreenKind>,
) -> Option<PathBuf> {
    if crate::loader::is_addon_excluded_for_active_profile(addon_name) {
        return None;
    }

    let addon_dirs = runtime_addon_dirs(state, addon_name);
    let tocs = borrow_state(state).ok()?.toc_cache();
    for addon_dir in addon_dirs {
        if let Some(toc_path) = crate::loader::find_toc_file(&addon_dir)
            && runtime_toc_matches_profile_and_screen(&tocs, &toc_path, screen)
        {
            return Some(toc_path);
        }
    }
    None
}

/// The directory of the registered add-on; the add-on roots are searched only for other names.
fn runtime_addon_dirs(state: &LuaState, addon_name: &str) -> Vec<PathBuf> {
    let registered = borrow_state(state).ok().and_then(|sim| {
        sim.addons
            .iter()
            .find(|addon| addon.folder_name == addon_name)
            .and_then(|addon| addon.addon_dir.clone())
    });
    match registered {
        Some(addon_dir) => vec![addon_dir],
        None => runtime_addon_bases(state)
            .into_iter()
            .map(|base| base.join(addon_name))
            .collect(),
    }
}

fn runtime_addon_bases(state: &LuaState) -> Vec<PathBuf> {
    match borrow_state(state) {
        Ok(sim) if !sim.addon_base_paths.is_empty() => sim.addon_base_paths.clone(),
        _ => default_runtime_addon_bases(),
    }
}

/// Addon names ignore case: stock `BarberShopFrame_LoadUI` asks for
/// `Blizzard_BarberShopUI`, which ships as `Blizzard_BarbershopUI`.
fn canonical_addon_name(state: &LuaState, requested: &str) -> String {
    let registered = borrow_state(state).ok().and_then(|sim| {
        sim.addons
            .iter()
            .find(|addon| addon.folder_name.eq_ignore_ascii_case(requested))
            .map(|addon| addon.folder_name.clone())
    });
    registered
        .or_else(|| addon_folder_ignoring_case(&runtime_addon_bases(state), requested))
        .unwrap_or_else(|| requested.to_owned())
}

fn addon_exists(state: &LuaState, addon_name: &str) -> bool {
    let registered = {
        let sim = match borrow_state(state) {
            Ok(sim) => sim,
            Err(_) => return false,
        };
        sim.addons.iter().any(|a| a.folder_name == addon_name)
    };
    registered || find_runtime_addon_toc_ignoring_screen(state, addon_name).is_some()
}

fn c_addons_get_addon_info(state: &mut LuaState) -> LuaResult<u32> {
    let addon = stack_val(state, 1);
    let Some(index) = addon_index_from_value(state, addon) else {
        if let Val::Str(_) = addon
            && let Some(addon_name) = val_to_string(state, addon)
            && addon_name.starts_with("Blizzard_")
            && !addon_exists(state, &addon_name)
        {
            return Ok(c_addons_missing::push_missing_addon_info(
                state,
                &addon_name,
            ));
        }
        state.push(Val::Nil);
        return Ok(1);
    };
    let info = {
        let sim = borrow_state(state)?;
        sim.addons.get(index).cloned()
    };
    let Some(info) = info else {
        state.push(Val::Nil);
        return Ok(1);
    };
    Ok(push_addon_info(state, &info))
}

fn c_addons_is_addon_loadable(state: &mut LuaState) -> LuaResult<u32> {
    let addon = stack_val(state, 1);
    let Some(addon_name) = addon_name_from_value(state, addon) else {
        state.push(Val::Bool(false));
        state.push(Val::Nil);
        return Ok(2);
    };

    let reason = if !addon_exists(state, &addon_name) {
        Some("MISSING")
    } else if addon_is_disabled(state, &addon_name) {
        Some("DISABLED")
    } else {
        None
    };

    state.push(Val::Bool(reason.is_none()));
    match reason {
        Some(reason) => {
            let reason = create_string(state, reason);
            state.push(reason);
        }
        None => state.push(Val::Nil),
    }
    Ok(2)
}

fn c_addons_does_addon_exist(state: &mut LuaState) -> LuaResult<u32> {
    let addon_name = addon_name_from_value(state, stack_val(state, 1)).unwrap_or_default();
    let exists = !addon_name.is_empty() && addon_exists(state, &addon_name);
    state.push(Val::Bool(exists));
    Ok(1)
}

pub fn c_addons_load_addon(state: &mut LuaState) -> LuaResult<u32> {
    let Some(addon_name) = addon_name_from_value(state, stack_val(state, 1)) else {
        return push_load_result(state, false, Some("MISSING"));
    };
    let addon_name = canonical_addon_name(state, &addon_name);
    crate::lua_api::warnings::begin_warning_operation_state(state)?;
    let result = request_addon_load(state, &addon_name, false);
    crate::lua_api::warnings::finish_warning_operation_state(state)?;
    match result {
        Ok(()) => push_load_result(state, true, None),
        Err(reason) => push_load_result(state, false, Some(&reason)),
    }
}

pub(super) fn request_addon_load(
    state: &mut LuaState,
    addon_name: &str,
    include_registered_load_with: bool,
) -> Result<(), String> {
    let private_enabled =
        registered_load_with_enabled(state, addon_name, include_registered_load_with);
    if !addon_exists(state, addon_name) && private_enabled.is_none() {
        return Err("MISSING".to_owned());
    }

    let (public_enabled, loaded_or_loading) = addon_request_state(state, addon_name);
    if loaded_or_loading {
        return Ok(());
    }
    let disabled = public_enabled
        .map(|enabled| !enabled)
        .unwrap_or(private_enabled == Some(false));
    if let Some(reason) = load_request_refusal(state, addon_name, disabled)? {
        return Err(reason.to_owned());
    }

    let saved_top = state.top;
    let saved_base = state.base;
    let saved_ci = state.ci;
    let result =
        c_addons_runtime::load_runtime_addon(state, addon_name).map_err(|error| error.to_string());
    state.top = saved_top;
    state.base = saved_base;
    state.ci = saved_ci;
    result
}

fn load_request_refusal(
    state: &LuaState,
    addon_name: &str,
    disabled: bool,
) -> Result<Option<&'static str>, String> {
    if !disabled {
        return Ok(None);
    }
    if crate::loader::uses_verified_load_with_semantics()
        && addon_has_wrong_active_interface(state, addon_name)?
    {
        return Ok(Some("WRONG_ACTIVE_INTERFACE"));
    }
    Ok(Some("DISABLED"))
}

fn addon_has_wrong_active_interface(state: &LuaState, addon_name: &str) -> Result<bool, String> {
    let Some(toc_path) = find_runtime_addon_toc_ignoring_screen(state, addon_name) else {
        return Ok(false);
    };
    let (tocs, screen) = {
        let sim = borrow_state(state).map_err(|error| error.to_string())?;
        (sim.toc_cache(), sim.screen_kind)
    };
    let toc = tocs
        .get(&toc_path)
        .map_err(|error| format!("Cannot read addon TOC {}: {error}", toc_path.display()))?;
    Ok(!toc.allows_screen(screen))
}

#[cfg(test)]
#[cfg_attr(not(feature = "client-mists"), allow(dead_code, unused_imports))]
mod tests {
    #[cfg(feature = "client-mists")]
    use super::*;
    #[cfg(feature = "client-mists")]
    use crate::lua_api::WowLuaEnv;
    #[cfg(feature = "client-mists")]
    use rilua::LuaApi;
    use std::path::{Path, PathBuf};
    use std::time::{SystemTime, UNIX_EPOCH};

    #[test]
    #[cfg(feature = "client-mists")]
    fn mists_runtime_addon_lookup_accepts_classic_panel_manager() {
        let ui = TempAddonBase::new("mists-classic-uiparent-panel-manager");
        ui.add_addon(
            "Blizzard_UIParentPanelManager",
            "Blizzard_UIParentPanelManager_Classic.toc",
            r#"
## Title: Blizzard_UIParentPanelManager
## AllowLoad: Game
## AllowLoadGameType: classic
Classic\UIParentPanelManager.lua
"#,
        );

        let env = WowLuaEnv::new().expect("lua env should initialize");
        env.state().borrow_mut().addon_base_paths = vec![ui.path.clone()];

        let found = {
            let lua = env.rilua();
            find_runtime_addon_toc(lua.state(), "Blizzard_UIParentPanelManager")
        };

        assert!(
            found.is_some(),
            "Mists should resolve the 5.5.4 Classic UIParentPanelManager variant"
        );
    }

    #[test]
    #[cfg(feature = "client-mists")]
    fn mists_runtime_addon_lookup_keeps_allowed_addons_available() {
        let ui = TempAddonBase::new("mists-allowed-addon");
        ui.add_addon(
            "Blizzard_AllowedRuntimeAddon",
            "Blizzard_AllowedRuntimeAddon.toc",
            r#"
## Title: Blizzard_AllowedRuntimeAddon
## AllowLoad: Game
Core.lua
"#,
        );

        let env = WowLuaEnv::new().expect("lua env should initialize");
        env.state().borrow_mut().addon_base_paths = vec![ui.path.clone()];

        let found = {
            let lua = env.rilua();
            find_runtime_addon_toc(lua.state(), "Blizzard_AllowedRuntimeAddon")
        };

        assert!(
            found.is_some(),
            "allowed runtime addons should still resolve"
        );
    }

    struct TempAddonBase {
        path: PathBuf,
    }

    impl TempAddonBase {
        fn new(suffix: &str) -> Self {
            let unique = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .expect("system clock should be after epoch")
                .as_nanos();
            let path = std::env::temp_dir().join(format!("wow-sim-c-addons-{suffix}-{unique}"));
            std::fs::create_dir_all(&path).expect("temp addon base should be created");
            Self { path }
        }

        fn add_addon(&self, addon_name: &str, toc_name: &str, toc_contents: &str) {
            let addon_dir = self.path.join(addon_name);
            std::fs::create_dir_all(&addon_dir).expect("addon dir should be created");
            std::fs::write(addon_dir.join(toc_name), toc_contents).expect("toc should be written");
            std::fs::write(addon_dir.join("Core.lua"), "").expect("Core.lua should be written");
            write_parent_file(&addon_dir, Path::new("Classic/UIParentPanelManager.lua"));
        }
    }

    impl Drop for TempAddonBase {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.path);
        }
    }

    fn write_parent_file(addon_dir: &Path, file_path: &Path) {
        let path = addon_dir.join(file_path);
        std::fs::create_dir_all(path.parent().expect("file path should have parent"))
            .expect("parent dir should be created");
        std::fs::write(path, "").expect("file should be written");
    }
}

#[cfg(all(test, any(modern_retail_api, classic_client_api)))]
#[test]
fn addon_optional_dependencies_project_original_toc_entries() {
    use std::fs;
    let env = crate::lua_api::WowLuaEnv::new().unwrap();
    let root = tempfile::tempdir().unwrap();
    for (name, content) in [
        (
            "OptionalOne",
            "## OptionalDeps: LibFirst, LibSecond\n## Dependencies: RequiredOne\n",
        ),
        (
            "OptionalTwo",
            "## OptionalDeps: LibThird\n## Dependencies: RequiredTwo\n",
        ),
    ] {
        let dir = root.path().join(name);
        fs::create_dir(&dir).unwrap();
        fs::write(dir.join(format!("{name}.toc")), content).unwrap();
    }
    env.scan_and_register_addons(root.path());
    env.exec(OPTIONAL_DEPS_CASE).unwrap();
}

#[cfg(all(test, any(modern_retail_api, classic_client_api)))]
const OPTIONAL_DEPS_CASE: &str = r#"
        local a,b = C_AddOns.GetAddOnOptionalDependencies('OptionalOne')
        assert(a == 'LibFirst' and b == 'LibSecond')
        assert(select('#', C_AddOns.GetAddOnOptionalDependencies('OptionalOne')) == 2)
        assert(C_AddOns.GetAddOnOptionalDependencies('OptionalTwo') == 'LibThird')
        assert(select('#', C_AddOns.GetAddOnOptionalDependencies('OptionalTwo')) == 1)
        assert(C_AddOns.GetAddOnDependencies('OptionalOne') == 'RequiredOne')
    "#;
