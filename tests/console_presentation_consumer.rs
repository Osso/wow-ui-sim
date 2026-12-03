#![cfg(any(feature = "client-retail", feature = "client-wowforever"))]

use wow_ui_sim::{lua_api::WowLuaEnv, screen::ScreenKind};

fn open_console() -> WowLuaEnv {
    let env = WowLuaEnv::new().unwrap();
    crate::common::load_game_startup_inventory(&env);
    env.sync_addon_names_to_lua();
    env.apply_post_load_workarounds();
    wow_ui_sim::startup::fire_startup_events_for_screen(&env, ScreenKind::Game);
    env.exec(r#"
        assert(C_AddOns.IsAddOnLoaded('Blizzard_Console'))
        A_Admin.FireEvent('TOGGLE_CONSOLE', true)
        assert(DeveloperConsole:IsVisible())
    "#).unwrap();
    env
}

#[test]
fn original_console_updates_both_fonts_after_height_change() {
    let env = open_console();
    env.exec(r#"
        for _, size in ipairs({18, 22}) do
            ConsoleSetFontHeight(size)
            local _, editHeight = DeveloperConsole.EditBox:GetFont()
            local _, messageHeight = DeveloperConsole.MessageFrame:GetFont()
            assert(editHeight == size and messageHeight == size - 2)
            assert(Blizzard_Console_SavedVars.fontHeight == size)
        end
    "#).unwrap();
}
