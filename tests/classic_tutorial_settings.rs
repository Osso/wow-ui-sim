//! Tutorial flags and the tutorial setting behind the stock tutorial window of Classic.
#![cfg(classic_client_api)]

use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::screen::ScreenKind;

fn game_env() -> WowLuaEnv {
    let env = WowLuaEnv::new().expect("Lua environment");
    crate::common::load_game_startup_inventory(&env);
    env.sync_addon_names_to_lua();
    env.apply_post_load_workarounds();
    wow_ui_sim::startup::fire_startup_events_for_screen(&env, ScreenKind::Game);
    env
}

#[test]
fn the_stock_tutorial_button_enables_and_resets_tutorials() {
    let env = game_env();

    env.exec(include_str!("classic_tutorial_settings/reset.lua"))
        .expect("stock tutorial window and settings button");
}

#[test]
fn the_tutorial_functions_do_not_write_the_setting() {
    let env = WowLuaEnv::new().expect("Lua environment");
    env.exec(
        r##"
        SetCVar("showTutorials", "1")
        assert(select("#", ClearTutorials()) == 0)
        assert(IsTutorialFlagged(1) and IsTutorialFlagged(61.9) and CanResetTutorials())
        assert(select("#", IsTutorialFlagged(0)) == 0 and select("#", IsTutorialFlagged(62)) == 0)
        assert(GetCVar("showTutorials") == "1")
        assert(select("#", GetNextCompleatedTutorial(1)) == 0, "no entry in the ordered list")

        SetCVar("showTutorials", "0")
        assert(select("#", ResetTutorials()) == 0)
        assert(IsTutorialFlagged(1) == false and not CanResetTutorials())
        assert(GetCVar("showTutorials") == "0")
        FlagTutorial(62)
        assert(CanResetTutorials() == false, "an unknown tutorial sets no flag")

        SetCVar("showTutorials", "2")
        assert(GetTutorialsEnabled() == true, "every value but zero turns the tutorials on")

        local ok, message = pcall(IsTutorialFlagged, "text")
        assert(not ok and message:find('Usage: Trigger("tutorial")', 1, true))
        "##,
    )
    .expect("tutorial functions");
}

#[cfg(feature = "client-mists")]
#[test]
fn flag_tutorial_names_itself_in_the_usage_error() {
    let env = WowLuaEnv::new().expect("Lua environment");
    env.exec(
        r#"
        local ok, message = pcall(FlagTutorial, "text")
        assert(not ok and message:find('Usage: FlagTutorial("tutorial")', 1, true))
        "#,
    )
    .expect("usage error");
}

/// The stock tutorial window opens for a triggered tutorial and closes again.
#[test]
fn the_stock_tutorial_window_opens_from_its_alert_button() {
    let env = game_env();
    env.exec(
        r#"
        SetCVar("showTutorials", "1")
        TriggerTutorial(2)
        assert(TutorialFrameAlertButton1:IsShown() and TutorialFrameAlertButton1.id == 2)
        TutorialFrameAlertButton1:Click()
        assert(TutorialFrame:IsShown() and TutorialFrame.id == 2)
        assert(TutorialFrameTitle:GetText() == TUTORIAL_TITLE2 and IsTutorialFlagged(2))
        TutorialFrame:Hide()
        assert(not TutorialFrame:IsShown() and GetCVar("showTutorials") == "1")
        "#,
    )
    .expect("classic tutorial window");
}
