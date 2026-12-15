#![cfg(any(feature = "client-retail", feature = "client-wowforever"))]

use wow_ui_sim::lua_api::WowLuaEnv;

#[test]
fn unavailable_match_returns_one_empty_table() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        local get = C_EndOfMatchUI.GetEndOfMatchDetails
        assert(select('#', get()) == 1)
        assert(next(get()) == nil)
    "#,
    )
    .unwrap();
}

#[cfg(feature = "client-wowforever")]
#[test]
fn forever_event_namespaces_and_survey_dialog_methods_are_published() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        assert(next(C_TalkingHead) == nil and next(C_Trophy) == nil)
        assert(select('#', C_WowSurvey.OpenSurvey()) == 0)
        assert(select('#', C_WowSurvey.TriggerSurveyServe(1)) == 0)
        assert(select('#', C_ExpansionTrial.OnTrialLevelUpDialogClicked()) == 0)
        assert(select('#', C_ExpansionTrial.OnTrialLevelUpDialogShown()) == 0)
    "#,
    )
    .unwrap();
}
