//! W9/W10 clean-room contract (cleanroom-answer-3): namespaces and functions
//! registered natively on Retail 70688 and Forever 70707, plus drift that must
//! stay absent. Profile-branched; PTR behavior is preserved, so only
//! profile-stable shapes are asserted on PTR.
#![cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]

use wow_ui_sim::client_profile::{ACTIVE, ClientProfile};
use wow_ui_sim::lua_api::WowLuaEnv;

fn exec(env: &WowLuaEnv, code: &str) {
    env.exec(code).unwrap();
}

fn assert_w9_tables(env: &WowLuaEnv) {
    exec(env, "assert(type(C_EndOfMatchUI) == 'table')");
    exec(
        env,
        "assert(type(C_EndOfMatchUI.GetEndOfMatchDetails) == 'function')",
    );
    exec(
        env,
        "assert(type(C_InterfaceFileManifest.GetInterfaceArtFiles) == 'function')",
    );
    exec(
        env,
        "assert(type(C_LevelSquish.ConvertPlayerLevel) == 'function')",
    );
    exec(
        env,
        "assert(type(C_LevelSquish.ConvertFollowerLevel) == 'function')",
    );
    exec(
        env,
        "assert(type(C_SystemVisibilityManager.IsSystemVisible) == 'function')",
    );
    exec(
        env,
        "assert(type(C_QuestItemUse.CanUseQuestItemOnObject) == 'function')",
    );
    exec(env, "assert(type(C_UserFeedback.SubmitBug) == 'function')");
    exec(
        env,
        "assert(type(C_UserFeedback.SubmitSuggestion) == 'function')",
    );
    exec(env, "assert(C_DuelInfo == nil)");
}

/// C_TalkingHead / C_Trophy: empty tables on Forever (W9); real models on
/// Retail are preserved, never removed. C_SkillInfo / C_Trainer carry real
/// members on Forever and are absent on Retail.
#[test]
fn event_only_namespaces_match_build_publication() {
    let env = WowLuaEnv::new().unwrap();
    assert!(ACTIVE.shares_retail_12_api());
    assert_w9_tables(&env);
    if ACTIVE == ClientProfile::WowForever {
        exec(
            &env,
            "assert(type(C_TalkingHead) == 'table' and next(C_TalkingHead) == nil)",
        );
        exec(
            &env,
            "assert(type(C_Trophy) == 'table' and next(C_Trophy) == nil)",
        );
        exec(
            &env,
            "assert(type(C_SkillInfo.GetNumSkillLines) == 'function')",
        );
        exec(&env, "assert(type(C_Trainer.GetTrainerType) == 'function')");
    }
    if ACTIVE == ClientProfile::Retail {
        exec(
            &env,
            "assert(type(C_TalkingHead.GetCurrentLineInfo) == 'function')",
        );
        exec(
            &env,
            "assert(type(C_Trophy.MonumentGetCount) == 'function')",
        );
        exec(&env, "assert(C_SkillInfo == nil and C_Trainer == nil)");
    }
}

fn assert_match_and_manifest_shapes(env: &WowLuaEnv) {
    exec(
        env,
        "local d = C_EndOfMatchUI.GetEndOfMatchDetails(); assert(type(d) == 'table')",
    );
    exec(
        env,
        "assert(select('#', C_EndOfMatchUI.GetEndOfMatchDetails()) == 1)",
    );
    exec(
        env,
        "assert(type(C_InterfaceFileManifest.GetInterfaceArtFiles()) == 'table')",
    );
}

fn assert_level_squish_shapes(env: &WowLuaEnv) {
    exec(env, "assert(C_LevelSquish.ConvertPlayerLevel(-1) == 0)");
    exec(env, "assert(C_LevelSquish.ConvertPlayerLevel(121) == 0)");
    exec(
        env,
        "assert(C_LevelSquish.ConvertFollowerLevel(200, 90) <= 121)",
    );
    exec(
        env,
        "assert(C_LevelSquish.ConvertFollowerLevel(50, 90) >= 0)",
    );
}

fn assert_misc_w9_shapes(env: &WowLuaEnv) {
    exec(
        env,
        "assert(type(C_SystemVisibilityManager.IsSystemVisible(0)) == 'boolean')",
    );
    exec(
        env,
        "assert(type(C_QuestItemUse.CanUseQuestItemOnObject(nil, 'player')) == 'boolean')",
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

/// W9 shapes: verified returns only. Backing tables are UNKNOWN; assertions
/// cover counts, types, and the verified out-of-range clamps.
#[test]
fn w9_function_shapes_and_clamps() {
    let env = WowLuaEnv::new().unwrap();
    assert_match_and_manifest_shapes(&env);
    assert_level_squish_shapes(&env);
    assert_misc_w9_shapes(&env);
}

fn assert_user_feedback_gate(env: &WowLuaEnv) {
    exec(
        env,
        "local fn = function() return C_UserFeedback.SubmitBug('x') end",
    );
    exec(
        env,
        "debug.setobjecttaint(fn, 'Probe'); assert(not pcall(fn))",
    );
    exec(
        env,
        "local fn2 = function() return C_UserFeedback.SubmitSuggestion('x') end",
    );
    exec(
        env,
        "debug.setobjecttaint(fn2, 'Probe'); assert(not pcall(fn2))",
    );
}

fn assert_survey_trial_gates(env: &WowLuaEnv) {
    exec(
        env,
        "local fn3 = function() return select('#', C_WowSurvey.OpenSurvey()) end",
    );
    exec(
        env,
        "debug.setobjecttaint(fn3, 'Probe'); assert(fn3() == 0)",
    );
    exec(env, "assert(select('#', C_WowSurvey.OpenSurvey()) == 0)");
    exec(
        env,
        "assert(select('#', C_WowSurvey.TriggerSurveyServe(1)) == 0)",
    );
    exec(
        env,
        "local fn4 = function() return select('#', C_ExpansionTrial.OnTrialLevelUpDialogClicked()) end",
    );
    exec(
        env,
        "debug.setobjecttaint(fn4, 'Probe'); assert(fn4() == 0)",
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

/// W10 gates: UserFeedback raises when restricted; survey/trial return
/// 0 values when restricted; token sell errors on a malformed GUID.
#[test]
fn w10_restriction_and_guid_gates() {
    let env = WowLuaEnv::new().unwrap();
    assert_user_feedback_gate(&env);
    assert_survey_trial_gates(&env);
    assert_token_guid_gate(&env);
}
