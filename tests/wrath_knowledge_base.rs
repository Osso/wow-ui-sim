//! The help window of Wrath with the original FrameXML (`KnowledgeBaseFrame.lua`, `HelpFrame.lua`).
#![cfg(feature = "client-wrath")]

use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::screen::ScreenKind;

fn run_in_help_window(check: &str) {
    let env = WowLuaEnv::new().expect("Lua environment");
    crate::common::load_game_startup_inventory(&env);
    env.sync_addon_names_to_lua();
    env.apply_post_load_workarounds();
    wow_ui_sim::startup::fire_startup_events_for_screen(&env, ScreenKind::Game);
    env.state().borrow_mut().lua_errors.clear();
    env.exec(
        r#"
        A_Admin.SetManualClock(100)
        HelpMicroButton:Click()
        assert(KnowledgeBaseFrame:IsVisible(), "the button opens the Knowledge Base")
        "#,
    )
    .expect("help window");
    env.exec(check).expect("Knowledge Base");
    assert_eq!(env.state().borrow().lua_errors, Vec::<String>::new());
}

#[test]
fn the_window_says_that_the_knowledge_base_is_not_available() {
    run_in_help_window(
        r#"
        assert(not KnowledgeBaseErrorFrame:IsShown(), "the answer comes after the request")
        A_Admin.AdvanceTime(.2)
        assert(KnowledgeBaseErrorFrame:IsVisible())
        assert(KnowledgeBaseErrorFrameText:GetText() == KBASE_ERROR_LOAD_FAILURE)
        assert(not KnowledgeBaseMotdText:GetText() and not KnowledgeBaseServerMessageText:GetText())

        KnowledgeBaseErrorFrame:Hide()
        assert(KnowledgeBaseFrameTopIssuesButton:IsEnabled(), "the player can try again")
        KnowledgeBaseFrameTopIssuesButton:Click()
        A_Admin.AdvanceTime(.2)
        assert(KnowledgeBaseErrorFrame:IsVisible())
        "#,
    );
}

#[test]
fn a_lag_report_closes_the_window_with_its_message() {
    run_in_help_window(
        r#"
        KnowledgeBaseFrameLag:Click()
        assert(HelpFrameLag:IsVisible())
        HelpReportLag("Loot")
        assert(not HelpFrame:IsShown() and StaticPopup_Visible("LAG_SUCCESS"))
        "#,
    );
}
