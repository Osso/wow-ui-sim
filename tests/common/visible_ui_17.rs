use wow_ui_sim::lua_api::WowLuaEnv;

pub fn startup() -> WowLuaEnv {
    startup_with(|_| {})
}

pub fn startup_with(prepare: impl FnOnce(&WowLuaEnv)) -> WowLuaEnv {
    let env = WowLuaEnv::new().unwrap();
    prepare(&env);
    crate::common::load_game_startup_inventory(&env);
    env.sync_addon_names_to_lua();
    env.apply_post_load_workarounds();
    wow_ui_sim::startup::fire_startup_events_for_screen(&env, wow_ui_sim::screen::ScreenKind::Game);
    env.set_screen_size(1600.0, 1200.0);
    env.fire_event("DISPLAY_SIZE_CHANGED").unwrap();
    env.exec("local p=StaticPopup_FindVisible('RPE_TURNSTRAFE_CHANGED'); if p then p:GetButton2():Click() end; A_Admin.SetManualClock(100)").unwrap();
    env
}
