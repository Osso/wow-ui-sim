#![cfg(feature = "client-wowforever")]

use wow_ui_sim::lua_api::WowLuaEnv;

fn startup() -> WowLuaEnv {
    let env = WowLuaEnv::new().unwrap();
    crate::common::load_game_startup_inventory(&env);
    env.sync_addon_names_to_lua();
    env.apply_post_load_workarounds();
    wow_ui_sim::startup::fire_startup_events_for_screen(&env, wow_ui_sim::screen::ScreenKind::Game);
    env.set_screen_size(1600.0, 1200.0);
    env.fire_event("DISPLAY_SIZE_CHANGED").unwrap();
    env
}

#[test]
fn original_forever_roll() {
    startup().exec(include_str!("fixtures/forever_visible_ui_16_shared/roll.lua")).unwrap();
}

#[test]
fn original_forever_charter_purchase() {
    let env = startup();
    env.exec(include_str!("fixtures/forever_visible_ui_16_shared/registrar.lua")).unwrap();
    assert_eq!(env.state().borrow().world.guild_charter_name.as_deref(), Some("Audit Guild"));
}
