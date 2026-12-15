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

#[cfg(feature = "client-retail")]
#[test]
fn token_sale_only_submits_item_guids() {
    let env = WowLuaEnv::new().unwrap();
    env.exec("assert(select('#', C_WowTokenUI.StartTokenSell('Player-1-100')) == 0)")
        .unwrap();
    assert!(env.state().borrow().wow_token.sale_request.is_none());
    env.exec("C_WowTokenUI.StartTokenSell('Item-0-2-122270')")
        .unwrap();
    assert_eq!(
        env.state().borrow().wow_token.sale_request.as_deref(),
        Some("Item-0-2-122270")
    );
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
