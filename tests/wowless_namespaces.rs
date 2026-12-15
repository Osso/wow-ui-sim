//! W9/W10 clean-room contract (cleanroom-answer-3), modeled cases only.
//! Retail 70688 and Forever 70707 publication; PTR is not authorized here.
//! Unmodeled shapes stay documented gaps in docs/specs/wowless-pass-w9-w10.md.
#![cfg(any(feature = "client-retail", feature = "client-wowforever"))]

use wow_ui_sim::client_profile::{ACTIVE, ClientProfile};
use wow_ui_sim::lua_api::WowLuaEnv;

fn exec(env: &WowLuaEnv, code: &str) {
    env.exec(code).unwrap();
}

fn assert_w9_tables_a(env: &WowLuaEnv) {
    exec(env, "assert(type(C_EndOfMatchUI) == 'table')");
    exec(
        env,
        "assert(type(C_EndOfMatchUI.GetEndOfMatchDetails) == 'function')",
    );
    exec(
        env,
        "assert(type(C_SystemVisibilityManager.IsSystemVisible) == 'function')",
    );
}

fn assert_w9_tables_b(env: &WowLuaEnv) {
    exec(env, "assert(type(C_UserFeedback.SubmitBug) == 'function')");
    exec(
        env,
        "assert(type(C_UserFeedback.SubmitSuggestion) == 'function')",
    );
    exec(env, "assert(C_DuelInfo == nil)");
}

fn assert_forever_event_tables(env: &WowLuaEnv) {
    exec(
        env,
        "assert(type(C_TalkingHead) == 'table' and next(C_TalkingHead) == nil)",
    );
    exec(
        env,
        "assert(type(C_Trophy) == 'table' and next(C_Trophy) == nil)",
    );
    exec(
        env,
        "assert(type(C_SkillInfo.GetNumSkillLines) == 'function')",
    );
    exec(env, "assert(type(C_Trainer.GetTrainerType) == 'function')");
}

fn assert_retail_models_preserved(env: &WowLuaEnv) {
    exec(
        env,
        "assert(type(C_TalkingHead.GetCurrentLineInfo) == 'function')",
    );
    exec(env, "assert(type(C_Trophy.MonumentGetCount) == 'function')");
    exec(env, "assert(C_SkillInfo == nil and C_Trainer == nil)");
}

/// C_TalkingHead / C_Trophy: empty tables on Forever (W9); real models on
/// Retail are preserved, never removed. C_DuelInfo is absent on both builds.
#[test]
fn event_only_namespaces_match_build_publication() {
    let env = WowLuaEnv::new().unwrap();
    assert!(ACTIVE.shares_retail_12_api());
    assert_w9_tables_a(&env);
    assert_w9_tables_b(&env);
    if ACTIVE == ClientProfile::WowForever {
        assert_forever_event_tables(&env);
    }
    if ACTIVE == ClientProfile::Retail {
        assert_retail_models_preserved(&env);
    }
}

fn assert_match_shape(env: &WowLuaEnv) {
    exec(
        env,
        "local d = C_EndOfMatchUI.GetEndOfMatchDetails(); assert(type(d) == 'table')",
    );
    exec(
        env,
        "assert(select('#', C_EndOfMatchUI.GetEndOfMatchDetails()) == 1)",
    );
}

fn assert_misc_w9_shapes(env: &WowLuaEnv) {
    exec(
        env,
        "assert(type(C_SystemVisibilityManager.IsSystemVisible(0)) == 'boolean')",
    );
    exec(
        env,
        "assert(type(C_UserFeedback.SubmitBug('x')) == 'boolean')",
    );
    exec(
        env,
        "assert(type(C_UserFeedback.SubmitSuggestion('x')) == 'boolean')",
    );
}

/// W9 shapes: verified returns only. Backing data is UNKNOWN; assertions
/// cover counts and types, never invented values.
#[test]
fn w9_function_shapes() {
    let env = WowLuaEnv::new().unwrap();
    assert_match_shape(&env);
    assert_misc_w9_shapes(&env);
}

fn assert_user_feedback_gate(env: &WowLuaEnv) {
    exec(
        env,
        "local fn = function() return C_UserFeedback.SubmitBug('x') end; debug.setobjecttaint(fn, 'Probe'); assert(not pcall(fn))",
    );
    exec(
        env,
        "local fn2 = function() return C_UserFeedback.SubmitSuggestion('x') end; debug.setobjecttaint(fn2, 'Probe'); assert(not pcall(fn2))",
    );
}

fn assert_survey_gates(env: &WowLuaEnv) {
    exec(
        env,
        "local fn3 = function() return select('#', C_WowSurvey.OpenSurvey()) end; debug.setobjecttaint(fn3, 'Probe'); assert(fn3() == 0)",
    );
    exec(env, "assert(select('#', C_WowSurvey.OpenSurvey()) == 0)");
    exec(
        env,
        "assert(select('#', C_WowSurvey.TriggerSurveyServe(1)) == 0)",
    );
}

fn assert_trial_gates(env: &WowLuaEnv) {
    exec(
        env,
        "local fn4 = function() return select('#', C_ExpansionTrial.OnTrialLevelUpDialogClicked()) end; debug.setobjecttaint(fn4, 'Probe'); assert(fn4() == 0)",
    );
    exec(
        env,
        "assert(select('#', C_ExpansionTrial.OnTrialLevelUpDialogClicked()) == 0)",
    );
    exec(
        env,
        "assert(select('#', C_ExpansionTrial.OnTrialLevelUpDialogShown()) == 0)",
    );
}

fn assert_survey_trial_gates(env: &WowLuaEnv) {
    assert_survey_gates(env);
    assert_trial_gates(env);
}

fn assert_token_guid_gate(env: &WowLuaEnv) {
    exec(
        env,
        "assert(type(C_WowTokenUI.StartTokenSell) == 'function')",
    );
    exec(
        env,
        "local ok = pcall(C_WowTokenUI.StartTokenSell, 'not-a-guid'); assert(not ok)",
    );
}

/// W10 gates: feedback raises when restricted; survey/trial return
/// 0 values when restricted; token sell errors on a malformed GUID.
#[test]
fn w10_restriction_and_guid_gates() {
    let env = WowLuaEnv::new().unwrap();
    assert_user_feedback_gate(&env);
    assert_survey_trial_gates(&env);
    assert_token_guid_gate(&env);
}
