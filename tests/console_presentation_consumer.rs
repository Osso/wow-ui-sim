#![cfg(any(feature = "client-retail", feature = "client-wowforever"))]

use wow_ui_sim::{lua_api::WowLuaEnv, screen::ScreenKind};

fn open_console() -> WowLuaEnv {
    let env = WowLuaEnv::new().unwrap();
    crate::common::load_game_startup_inventory(&env);
    env.sync_addon_names_to_lua();
    wow_ui_sim::startup::fire_startup_events_for_screen(&env, ScreenKind::Game);
    env.exec(
        r#"
        assert(C_AddOns.IsAddOnLoaded('Blizzard_Console'))
        A_Admin.FireEvent('TOGGLE_CONSOLE', true)
        assert(DeveloperConsole:IsVisible())
    "#,
    )
    .unwrap();
    env
}

#[test]
fn original_console_updates_both_fonts_after_height_change() {
    let env = open_console();
    env.exec(
        r#"
        for _, size in ipairs({18, 22}) do
            ConsoleSetFontHeight(size)
            local _, editHeight = DeveloperConsole.EditBox:GetFont()
            local _, messageHeight = DeveloperConsole.MessageFrame:GetFont()
            assert(editHeight == size and messageHeight == size - 2)
            assert(Blizzard_Console_SavedVars.fontHeight == size)
        end
    "#,
    )
    .unwrap();
}

#[test]
fn original_console_displays_distinct_supplied_message_colors() {
    let env = open_console();
    env.exec(
        r#"
        local frame = DeveloperConsole.MessageFrame
        A_Admin.FireEvent('CONSOLE_CLEAR')
        local first = Enum.ConsoleColorType.DefaultColor
        local second = Enum.ConsoleColorType.ErrorColor
        A_Admin.SetConsoleColor(first, 0.25, 0.5, 0.75)
        A_Admin.SetConsoleColor(second, 0.75, 0.25, 0.5)
        A_Admin.FireEvent('CONSOLE_MESSAGE', 'First observation', first)
        A_Admin.FireEvent('CONSOLE_MESSAGE', 'Second observation', second)
        local function check(text, red, green, blue)
            for index = 1, frame:GetNumMessages() do
                local line, r, g, b = frame:GetMessageInfo(index)
                if line == text then
                    assert(r == red and g == green and b == blue, text)
                    return
                end
            end
            error('Missing message: '..text)
        end
        check('First observation', 0.25, 0.5, 0.75)
        check('Second observation', 0.75, 0.25, 0.5)
        A_Admin.SetConsoleColor(first, 0.5, 0.75, 0.25)
        check('First observation', 0.5, 0.75, 0.25)
        check('Second observation', 0.75, 0.25, 0.5)
    "#,
    )
    .unwrap();
}
