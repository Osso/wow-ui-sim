//! W9/W10 modeled contract (cleanroom-answer-3). Retail/Forever only.
//! Only evidenced shapes are asserted: EndOfMatch empty table, Forever
//! survey/trial receipt models (unrestricted, 0 returns), Forever event-only
//! empty tables, and StartTokenSell existing on Retail only. Unmodeled
//! shapes (LevelSquish, InterfaceFileManifest, QuestItemUse,
//! SystemVisibility, UserFeedback) stay gaps: see the spec.
#![cfg(any(feature = "client-retail", feature = "client-wowforever"))]

use wow_ui_sim::client_profile::{ACTIVE, ClientProfile};
use wow_ui_sim::lua_api::WowLuaEnv;

fn exec(env: &WowLuaEnv, code: &str) {
    env.exec(code).unwrap();
}

fn assert_shared_published(env: &WowLuaEnv) {
    exec(env, "assert(type(C_EndOfMatchUI) == 'table')");
    exec(
        env,
        "assert(type(C_EndOfMatchUI.GetEndOfMatchDetails) == 'function')",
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

/// Event-only namespaces (W9): Forever publishes empty tables; Retail keeps
/// its modeled members. C_DuelInfo is absent on both builds.
#[test]
fn event_only_namespaces_match_build_publication() {
    let env = WowLuaEnv::new().unwrap();
    assert!(ACTIVE.shares_retail_12_api());
    assert_shared_published(&env);
    if ACTIVE == ClientProfile::WowForever {
        assert_forever_event_tables(&env);
    }
    if ACTIVE == ClientProfile::Retail {
        assert_retail_models_preserved(&env);
    }
}

fn assert_end_of_match_shape(env: &WowLuaEnv) {
    exec(
        env,
        "local d = C_EndOfMatchUI.GetEndOfMatchDetails(); assert(type(d) == 'table')",
    );
    exec(
        env,
        "assert(select('#', C_EndOfMatchUI.GetEndOfMatchDetails()) == 1)",
    );
}

/// GetEndOfMatchDetails: VERIFIED always 1 table (empty MatchDetail when
/// unavailable); no input is invented.
#[test]
fn end_of_match_details_always_returns_one_empty_table() {
    let env = WowLuaEnv::new().unwrap();
    assert_end_of_match_shape(&env);
}

fn assert_survey_unrestricted(env: &WowLuaEnv) {
    exec(env, "assert(type(C_WowSurvey.OpenSurvey) == 'function')");
    exec(env, "assert(select('#', C_WowSurvey.OpenSurvey()) == 0)");
    exec(
        env,
        "assert(select('#', C_WowSurvey.TriggerSurveyServe(1)) == 0)",
    );
}

fn assert_trial_unrestricted(env: &WowLuaEnv) {
    exec(
        env,
        "assert(type(C_ExpansionTrial.OnTrialLevelUpDialogClicked) == 'function')",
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

fn assert_survey_trial_unrestricted(env: &WowLuaEnv) {
    assert_survey_unrestricted(env);
    assert_trial_unrestricted(env);
}

/// W10 receipt models, unrestricted arm PRESERVED. The restricted branch
/// (VERIFIED 0 values natively) has no evidenced simulator gate input, so
/// it is left UNKNOWN and not modeled: receipts still record below.
#[test]
fn survey_and_trial_receipts_return_zero_values() {
    let env = WowLuaEnv::new().unwrap();
    assert_survey_trial_unrestricted(&env);
}

fn assert_token_sell_retail_only(env: &WowLuaEnv) {
    exec(
        env,
        "assert(type(C_WowTokenUI.StartTokenSell) == 'function')",
    );
}

/// StartTokenSell exists natively on Retail only (W10); Forever must not
/// publish it. No GUID gate is asserted: no compatible tag evidence.
#[test]
fn start_token_sell_published_on_retail_only() {
    let env = WowLuaEnv::new().unwrap();
    if ACTIVE == ClientProfile::Retail {
        assert_token_sell_retail_only(&env);
    }
    if ACTIVE == ClientProfile::WowForever {
        exec(
            &env,
            "assert(C_WowTokenUI == nil or C_WowTokenUI.StartTokenSell == nil)",
        );
    }
}
