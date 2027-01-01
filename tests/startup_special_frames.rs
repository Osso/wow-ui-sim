//! The start leaves the windows of an addon as the addon set them. See `docs/specs/startup-stock-ui.md`.

use std::path::{Path, PathBuf};

use wow_ui_sim::loader::load_addon_with_saved_vars;
use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::saved_variables::SavedVariablesManager;

const ADDON: &str = "WelcomeWindow";

fn start_with_addon(storage: &Path) -> (WowLuaEnv, SavedVariablesManager) {
    let env = WowLuaEnv::new().expect("Lua environment");
    let mut saved = SavedVariablesManager::with_storage_dir(storage.to_path_buf());
    let toc = PathBuf::from(env!("WOW_UI_SIM_TEST_SOURCE_ROOT"))
        .join("tests/fixtures")
        .join(ADDON)
        .join("WelcomeWindow.toc");
    load_addon_with_saved_vars(&env.loader_env(), &toc, &mut saved).expect("addon should load");
    wow_ui_sim::startup::settle_headless_startup(&env);
    (env, saved)
}

fn shown_windows(env: &WowLuaEnv) -> (bool, bool) {
    env.eval("return WelcomeWindow_Welcome:IsShown(), WelcomeWindow_Bag:IsShown()")
        .expect("window state")
}

#[test]
fn a_welcome_window_opens_until_its_saved_choice_exists() {
    let storage = tempfile::tempdir().expect("storage");

    let (env, saved) = start_with_addon(storage.path());
    assert_eq!(shown_windows(&env), (true, true), "first start");
    env.exec("WelcomeWindow_Choose('single')").expect("choice");
    env.loader_env()
        .with_state(|state| saved.save_addon(state, ADDON))
        .expect("save the choice");

    let (env, _saved) = start_with_addon(storage.path());
    assert_eq!(shown_windows(&env), (false, false), "start with a choice");
}
