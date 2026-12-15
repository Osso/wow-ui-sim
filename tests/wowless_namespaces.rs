//! W9/W10 clean-room contract (cleanroom-answer-3): namespaces and functions
//! registered natively on Retail 70688 and Forever 70707, plus drift that must
//! stay absent. Profile-branched at the assertion level; PTR behavior is
//! preserved, so only profile-stable shapes are asserted on PTR.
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

/// C_TalkingHead / C_Trophy: empty tables on Forever (W9), real models on
/// Retail (preserve, do not remove). C_DuelInfo absent on both builds.
#[test]
fn event_only_namespaces_match_build_publication() {
    let env = WowLuaEnv::new().unwrap();
    assert!(ACTIVE.shares_retail_12_api());
    exec(
        &env,
        "assert(type(C_EndOfMatchUI) == 'table' and type(C_EndOfMatchUI.GetEndOfMatchDetails) == 'function')",
    );
    exec(
        &env,
        "assert(type(C_InterfaceFileManifest) == 'table' and type(C_InterfaceFileManifest.GetInterfaceArtFiles) == 'function')",
    );
    exec(
        &env,
        "assert(type(C_LevelSquish) == 'table' and type(C_LevelSquish.ConvertPlayerLevel) == 'function' and type(C_LevelSquish.ConvertFollowerLevel) == 'function')",
    );
    exec(
        &env,
        "assert(type(C_SystemVisibilityManager) == 'table' and type(C_SystemVisibilityManager.IsSystemVisible) == 'function')",
    );
    exec(
        &env,
        "assert(type(C_QuestItemUse) == 'table' and type(C_QuestItemUse.CanUseQuestItemOnObject) == 'function')",
    );
    exec(
        &env,
        "assert(type(C_UserFeedback) == 'table' and type(C_UserFeedback.SubmitBug) == 'function' and type(C_UserFeedback.SubmitSuggestion) == 'function')",
    );
    exec(&env, "assert(C_DuelInfo == nil)");
    if ACTIVE == ClientProfile::WowForever {
        exec(
            &env,
            "assert(type(C_TalkingHead) == 'table' and next(C_TalkingHead) == nil)",
        );
        exec(
            &env,
            "assert(type(C_Trophy) == 'table' and next(C_Trophy) == nil)",
        );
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
        exec(
            &env,
            "assert(type(C_SkillInfo) == nil and type(C_Trainer) == nil)",
        );
    }
    if ACTIVE == ClientProfile::WowForever {
        exec(
            &env,
            "assert(type(C_SkillInfo.GetNumSkillLines) == 'function')",
        );
        exec(&env, "assert(type(C_Trainer.GetTrainerType) == 'function')");
    }
}

/// W9 shapes: verified returns only. Backing tables are UNKNOWN; assertions
/// cover counts, types, and the verified out-of-range clamps.
#[test]
fn w9_function_shapes_and_clamps() {
    let env = WowLuaEnv::new().unwrap();
    exec(
        &env,
        "local d = C_EndOfMatchUI.GetEndOfMatchDetails(); assert(type(d) == 'table' and select('#', C_EndOfMatchUI.GetEndOfMatchDetails()) == 1)",
    );
    exec(
        &env,
        "assert(type(C_InterfaceFileManifest.GetInterfaceArtFiles()) == 'table')",
    );
    exec(
        &env,
        "assert(C_LevelSquish.ConvertPlayerLevel(-1) == 0 and C_LevelSquish.ConvertPlayerLevel(121) == 0)",
    );
    exec(
        &env,
        "assert(C_LevelSquish.ConvertFollowerLevel(200, 90) <= 121 and C_LevelSquish.ConvertFollowerLevel(50, 90) >= 0)",
    );
    exec(
        &env,
        "assert(type(C_SystemVisibilityManager.IsSystemVisible(0)) == 'boolean')",
    );
    exec(
        &env,
        "assert(type(C_QuestItemUse.CanUseQuestItemOnObject(nil, 'player')) == 'boolean')",
    );
    exec(
        &env,
        "assert(type(C_UserFeedback.SubmitBug('x')) == 'boolean' and type(C_UserFeedback.SubmitSuggestion('x')) == 'boolean')",
    );
}

/// W10 gates: UserFeedback restricted error, survey restricted 0-values,
/// trial restricted 0-values, token GUID gate errors on a malformed GUID.
#[test]
fn w10_restriction_and_guid_gates() {
    let env = WowLuaEnv::new().unwrap();
    exec(
        &env,
        "local fn = function() return C_UserFeedback.SubmitBug('x') end; debug.setobjecttaint(fn, 'Probe'); local ok = pcall(fn); assert(not ok)",
    );
    exec(
        &env,
        "local fn2 = function() return C_UserFeedback.SubmitSuggestion('x') end; debug.setobjecttaint(fn2, 'Probe'); assert(not pcall(fn2))",
    );
    exec(
        &env,
        "local fn3 = function() return select('#', C_WowSurvey.OpenSurvey()) end; debug.setobjecttaint(fn3, 'Probe'); assert(fn3() == 0)",
    );
    exec(
        &env,
        "assert(select('#', C_WowSurvey.OpenSurvey()) == 0 and select('#', C_WowSurvey.TriggerSurveyServe(1)) == 0)",
    );
    exec(
        &env,
        "local fn4 = function() return select('#', C_ExpansionTrial.OnTrialLevelUpDialogClicked()) end; debug.setobjecttaint(fn4, 'Probe'); assert(fn4() == 0)",
    );
    exec(
        &env,
        "assert(select('#', C_ExpansionTrial.OnTrialLevelUpDialogClicked()) == 0 and select('#', C_ExpansionTrial.OnTrialLevelUpDialogShown()) == 0)",
    );
    exec(
        &env,
        "local ok3 = pcall(C_WowTokenUI.StartTokenSell, 'not-a-guid'); assert(not ok3)",
    );
    exec(
        &env,
        "assert(type(C_WowTokenUI.StartTokenSell) == 'function' and type(C_WowSurvey.OpenSurvey) == 'function')",
    );
}
