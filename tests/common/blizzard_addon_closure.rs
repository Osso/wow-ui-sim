//! Dependency-closure loading without panel, startup, or process fixtures.

use std::path::{Path, PathBuf};

use wow_ui_sim::loader::{
    BlizzardAddonOverride, LoadError, LoadResult, discover_all_blizzard_addons,
    discover_blizzard_addon_closure_for_screen_with_overrides, load_addon,
    load_startup_addon_without_event, register_load_with_addons, uses_verified_load_with_semantics,
};
use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::screen::ScreenKind;

pub fn blizzard_ui_dir() -> PathBuf {
    wow_ui_sim::paths::default_blizzard_ui_addons_path()
        .expect("Blizzard UI cache should be available")
}

/// Make `load_full_addon` load the addons that name another addon in `## LoadWith`.
/// Classic UIParentPanelManager and UIErrorsFrame name Blizzard_UIParent there, and
/// no TOC names them as a dependency.
pub fn register_load_with_followers(env: &WowLuaEnv, ui_dir: &Path) {
    if !uses_verified_load_with_semantics() {
        register_load_with_addons(&env.loader_env(), &discover_all_blizzard_addons(ui_dir));
    }
}

/// Load one addon, then its registered `LoadWith` followers as the application start does.
/// The callers fire ADDON_LOADED themselves where they need it.
pub fn load_full_addon(env: &WowLuaEnv, toc_path: &Path) -> Result<LoadResult, LoadError> {
    if uses_verified_load_with_semantics() {
        load_addon(&env.loader_env(), toc_path)
    } else {
        load_startup_addon_without_event(&env.loader_env(), toc_path)
    }
}

pub fn load_blizzard_addon_closure_into_env(
    env: &WowLuaEnv,
    ui_dir: &Path,
    roots: &[&str],
    overrides: &[BlizzardAddonOverride<'_>],
) -> Vec<String> {
    load_blizzard_addon_closure_for_screen_into_env(env, ui_dir, ScreenKind::Game, roots, overrides)
}

pub fn load_blizzard_addon_closure_for_screen_into_env(
    env: &WowLuaEnv,
    ui_dir: &Path,
    screen: ScreenKind,
    roots: &[&str],
    overrides: &[BlizzardAddonOverride<'_>],
) -> Vec<String> {
    let addons =
        discover_blizzard_addon_closure_for_screen_with_overrides(ui_dir, screen, roots, overrides);
    register_load_with_followers(env, ui_dir);
    supply_encounter_bar(env, &addons);
    load_discovered_blizzard_addons_into_env(env, addons)
}

/// `Blizzard_UIWidgets` parents its power bar container to `EncounterBar`, a frame of
/// `Blizzard_UnitFrame`, which the game loads before it and no TOC names as a dependency.
/// Without the frame the load reports `Couldn't find frame parent`. The container calls both
/// methods in its OnLoad, also for an empty widget set. `ui_widget_manager_hud_containers`
/// covers the real frame.
fn supply_encounter_bar(env: &WowLuaEnv, addons: &[(String, PathBuf)]) {
    let has = |addon: &str| addons.iter().any(|(name, _)| name == addon);
    if has("Blizzard_UIWidgets") && !has("Blizzard_UnitFrame") {
        env.exec(
            r#"
            if not EncounterBar then
                local bar = CreateFrame('Frame', 'EncounterBar', UIParent)
                function bar:Layout() end
                function bar:IsInDefaultPosition() return false end
            end
            "#,
        )
        .expect("supply the parent of the widget power bar container");
    }
}

pub fn load_discovered_blizzard_addons_into_env(
    env: &WowLuaEnv,
    addons: Vec<(String, PathBuf)>,
) -> Vec<String> {
    let mut loaded = Vec::new();
    for (name, toc_path) in addons {
        if !is_addon_loaded(env, &name) {
            if let Err(error) = load_full_addon(env, &toc_path) {
                panic!("{name} should load in the Blizzard addon closure harness: {error}");
            }
        }
        loaded.push(name);
    }
    loaded
}

pub fn is_addon_loaded(env: &WowLuaEnv, name: &str) -> bool {
    env.state().borrow().addons.iter().any(|addon| {
        addon.folder_name == name && addon.is_loaded_in_environment(addon.use_secure_env)
    })
}

pub fn build_blizzard_addon_closure_env(
    ui_dir: &Path,
    roots: &[&str],
    overrides: &[BlizzardAddonOverride<'_>],
) -> (WowLuaEnv, Vec<String>) {
    let env = new_blizzard_addon_env(ui_dir);
    let loaded = load_blizzard_addon_closure_into_env(&env, ui_dir, roots, overrides);
    (env, loaded)
}

pub fn new_blizzard_addon_env(ui_dir: &Path) -> WowLuaEnv {
    new_blizzard_addon_env_for_screen(ui_dir, ScreenKind::Game)
}

pub(super) fn new_blizzard_addon_env_for_screen(ui_dir: &Path, screen: ScreenKind) -> WowLuaEnv {
    let env = WowLuaEnv::new().expect("failed to create Lua environment");
    env.set_screen_size(1024.0, 768.0);
    env.set_screen_mode(screen);

    let ui = ui_dir.to_path_buf();
    {
        let mut state = env.state().borrow_mut();
        state.addon_base_paths = vec![ui];
    }

    env
}
