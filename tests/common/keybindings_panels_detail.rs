//! Shared setup for keybinding panel detail integration tests.

use crate::common;
use wow_ui_sim::lua_api::WowLuaEnv;

pub(crate) fn setup_env() -> common::LockedEnv {
    common::lock_env(|| {
        let env = WowLuaEnv::new().expect("Failed to create Lua environment");
        env.set_screen_size(1024.0, 768.0);
        common::supply_empty_forever_spellbook_outfits(&env);
        common::panel_fixtures::seed_addon_search_paths(&env);
        if cfg!(feature = "client-wrath") {
            initialize_wrath_binding_panel(&env);
        } else {
            common::panel_fixtures::start_panel_ui(&env);
        }
        env
    })
}

pub(crate) fn frame_is_shown(env: &WowLuaEnv, frame_name: &str) -> bool {
    let code = format!("return {frame_name} ~= nil and {frame_name}:IsShown() == true");
    env.eval::<bool>(&code).unwrap_or(false)
}

pub(crate) fn install_test_error_handler(env: &WowLuaEnv) {
    common::install_error_collector(env, "__test_errors");
}

pub(crate) fn drain_test_errors(env: &WowLuaEnv) -> Vec<String> {
    common::drain_string_table(env, "__test_errors")
}

fn initialize_wrath_binding_panel(env: &WowLuaEnv) {
    common::panel_fixtures::load_wrath_panel_core(env);
    env.state().borrow_mut().known_spells = [6603, 635, 19750].into();
    env.exec("A_Admin.SetGuildInfo('Binding fixture', 'Member', 1); SetCVar('ShowAllSpellRanks', '1'); assert(IsInGuild()); assert(GetNumSpellTabs() > 0)")
        .expect("seed Wrath binding panel state");
    env.apply_post_load_workarounds();
    common::panel_fixtures::fire_startup_events(env);
}
