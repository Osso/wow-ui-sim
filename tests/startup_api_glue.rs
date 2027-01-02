//! Smoke tests for startup-surface stubs added to unblock Blizzard addon loading.

#[path = "startup_api_stubs/common.rs"]
mod startup_api_common;

use startup_api_common::*;
use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::screen::ScreenKind;

fn character_select_env() -> WowLuaEnv {
    let env = env();
    env.set_screen_mode(ScreenKind::CharacterSelect);
    env
}

type GlueRuntimeProbe = (
    String,
    bool,
    bool,
    String,
    bool,
    String,
    String,
    bool,
    f64,
    String,
    String,
    String,
    bool,
    bool,
);

type GlueCharacterSelectProbe = (
    bool,
    bool,
    bool,
    String,
    f64,
    f64,
    bool,
    String,
    String,
    bool,
    bool,
);

const GLUE_RUNTIME_LUA: &str = r#"
    local saved = GetSavedAccountList()

    return type(C_UI),
           C_UI.ShouldUIParentAvoidNotch(),
           C_UI.DoesAnyDisplayHaveNotch(),
           type(C_Glue),
           C_Glue.IsFirstLoadThisSession(),
           GetSavedAccountName(),
           saved,
           WasScreenFirstDisplayed("login"),
           GetLoginScreenBackground(42, 7),
           type(GetMinimumExpansionLevel()),
           select('#', GetServerName()) == 0 and "none" or type((GetServerName())),
           type(PlayerSpellsUtil),
           type(PlayerSpellsUtil) == "table" and type(PlayerSpellsUtil.ToggleSpellBookFrame) == "function",
           type(PlayerSpellsUtil) == "table" and type(PlayerSpellsUtil.ToggleClassTalentFrame) == "function"
"#;

#[test]
fn glue_runtime_helpers_exist_with_safe_defaults() {
    let probe: GlueRuntimeProbe = character_select_env()
        .eval(GLUE_RUNTIME_LUA)
        .expect("glue runtime helpers should be callable");
    assert_glue_session(&probe);
    assert_glue_background(&probe);
    assert_glue_utilities(&probe);
}

fn assert_glue_session(probe: &GlueRuntimeProbe) {
    let (
        c_ui_type,
        avoids_notch,
        has_display_notch,
        c_glue_type,
        first_load,
        saved_account_name,
        saved_account_list,
        screen_first_displayed,
        ..,
    ) = probe;
    assert_eq!(c_ui_type, "table");
    assert!(!*avoids_notch);
    assert!(!*has_display_notch);
    assert_eq!(c_glue_type, "table");
    assert!(!*first_load);
    assert_eq!(saved_account_name, "");
    assert_eq!(saved_account_list, "");
    assert!(!*screen_first_displayed);
}

fn assert_glue_background(probe: &GlueRuntimeProbe) {
    let (_, _, _, _, _, _, _, _, login_background, min_expansion_level_type, server_name_type, ..) =
        probe;
    // R88ad.9: there is no native background object, so the low-resolution file wins.
    assert_eq!(*login_background, 7.0);
    assert_eq!(min_expansion_level_type, "number");
    // R88ad.8: no value while the connection flag is clear.
    assert_eq!(server_name_type, "none");
}

fn assert_glue_utilities(probe: &GlueRuntimeProbe) {
    let (.., player_spells_util_type, has_spellbook_toggle, has_talent_toggle) = probe;
    assert_eq!(player_spells_util_type, "nil");
    assert!(!*has_spellbook_toggle);
    assert!(!*has_talent_toggle);
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
#[test]
fn four_warband_groups_are_the_default_maximum() {
    let groups: f64 = character_select_env()
        .eval("return GetMaxWarbandGroupCount()")
        .unwrap();
    assert_eq!(groups, 4.0);
}

#[cfg(modern_retail_api)]
#[test]
fn the_upgrade_expansion_has_a_default() {
    let level: f64 = env().eval("return GetUpgradeExpansionLevel()").unwrap();
    assert_eq!(level, 80.0);
}

#[test]
fn glue_character_select_helpers_exist_with_safe_defaults() {
    let env = character_select_env();
    // Wrath does not have the two functions.
    let (expansion_trial_probe, undelete_probe) = if cfg!(feature = "client-wrath") {
        (
            "IsExpansionTrial ~= nil",
            "GetCharacterUndeleteStatus ~= nil, false",
        )
    } else {
        ("IsExpansionTrial()", "GetCharacterUndeleteStatus()")
    };
    let (
        set_model_frame_ok,
        set_map_scene_ok,
        set_world_frame_ok,
        timerunning_season_kind,
        min_render_scale,
        max_render_scale,
        expansion_trial,
        recruit_active_type,
        recruit_faction_type,
        undelete_enabled,
        undelete_cooldown,
    ): GlueCharacterSelectProbe = env
        .eval(
            &r#"
            local frame = CreateFrame("Frame", "CodexGlueWorldFrame", UIParent)
            local setWorldFrameOK = pcall(function()
                SetWorldFrameStrata(frame)
            end)
            local setModelFrameOK = pcall(function()
                SetCharSelectModelFrame("ModelFFX")
            end)
            local setMapSceneOK = pcall(function()
                SetCharSelectMapSceneFrame("MapScene")
            end)

            return setModelFrameOK,
                   setMapSceneOK,
                   setWorldFrameOK,
                   type(GetActiveTimerunningSeasonID()),
                   GetMinRenderScale(),
                   GetMaxRenderScale(),
                   __EXPANSION_TRIAL__,
                   type(select(1, C_RecruitAFriend.GetRecruitInfo())),
                   type(select(2, C_RecruitAFriend.GetRecruitInfo())),
                   __UNDELETE__
            "#
            .replace("__EXPANSION_TRIAL__", expansion_trial_probe)
            .replace("__UNDELETE__", undelete_probe),
        )
        .expect("glue character-select helpers should be callable");

    assert!(set_model_frame_ok);
    assert!(set_map_scene_ok);
    assert!(set_world_frame_ok);
    assert_eq!(timerunning_season_kind, "nil");
    assert_eq!(min_render_scale, 0.5);
    assert_eq!(max_render_scale, 1.0);
    assert!(!expansion_trial);
    assert_eq!(recruit_active_type, "boolean");
    assert_eq!(recruit_faction_type, "nil");
    assert!(!undelete_enabled);
    assert!(!undelete_cooldown);
}

#[test]
fn c_lfg_info_can_player_use_premade_group_can_be_disabled() {
    let env = env();
    env.exec("A_Admin.SetCanUsePremadeGroup(false)").unwrap();
    let can_use: bool = env
        .eval("return C_LFGInfo.CanPlayerUsePremadeGroup()")
        .unwrap();
    assert!(
        !can_use,
        "premade group finder is not simulated, so the callsite takes the \
         'cannot use' branch and skips the premade promo UI"
    );
}

#[test]
fn recruit_a_friend_surface_preserves_explicitly_supplied_version_fields() {
    let env = env();
    env.exec("A_Admin.AddRAFVersion(1, 4, 1, 3, 0, 0)").unwrap();
    let expected_enabled = if cfg!(modern_retail_api) {
        "absent"
    } else {
        "false"
    };
    let enabled_probe: String = env.eval("local enabled = C_RecruitAFriend.IsEnabled; return enabled and tostring(enabled()) or 'absent'").unwrap();
    assert_eq!(enabled_probe, expected_enabled);
    env.exec(
        r#"
        local info = C_RecruitAFriend.GetRAFInfo()
        local active, faction = C_RecruitAFriend.GetRecruitInfo()
        assert(C_RecruitAFriend.IsRecruitingEnabled() == false)
        assert(#info.versions == 1 and #info.recruits == 0)
        assert(info.claimInProgress == false and active == false and type(faction) == "nil")
        local version = info.versions[1]
        assert(version.rafVersion == 1 and version.monthCount.lifetimeMonths == 4)
        assert(version.monthCount.spentMonths == 1 and version.monthCount.availableMonths == 3)
        assert(#version.rewards == 0 and version.nextReward == nil)
        assert(version.numRecruits == 0 and version.numAffordableRewards == 0)
    "#,
    )
    .unwrap();
}

#[test]
fn recruit_a_friend_surface_returns_disabled_empty_defaults() {
    let env = env();
    let (
        enabled_probe,
        recruiting_enabled,
        versions_len,
        recruits_len,
        claim_in_progress,
        recruit_active,
        recruit_faction_type,
    ): (String, bool, f64, f64, bool, bool, String) = env
        .eval(
            r#"
            local info = C_RecruitAFriend.GetRAFInfo()
            local active, faction = C_RecruitAFriend.GetRecruitInfo()
            local enabled = C_RecruitAFriend.IsEnabled
            return enabled and tostring(enabled()) or "absent",
                   C_RecruitAFriend.IsRecruitingEnabled(),
                   #info.versions,
                   #info.recruits,
                   info.claimInProgress,
                   active,
                   type(faction)
            "#,
        )
        .expect("Recruit-A-Friend fallback surface should be callable");
    // 12.1.0 removed C_RecruitAFriend.IsEnabled.
    let expected_enabled = if cfg!(modern_retail_api) {
        "absent"
    } else {
        "false"
    };
    assert_eq!(enabled_probe, expected_enabled);
    assert!(!recruiting_enabled);
    assert_eq!(versions_len, 0.0);
    assert_eq!(recruits_len, 0.0);
    assert!(!claim_in_progress);
    assert!(!recruit_active);
    assert_eq!(recruit_faction_type, "nil");
}

#[cfg(classic_client_api)]
#[test]
fn classic_glue_calls_take_the_arguments_of_the_stock_screens() {
    let env = character_select_env();
    env.exec(
        r#"
        local low = 'Interface\\Glues\\Models\\Low.m2'
        assert(GetLoginScreenBackground('Interface\\Glues\\Models\\High.m2', low) == low)
        assert(select('#', SetUsesToken(false)) == 0)
        assert(select('#', PlayGlueMusic(6785)) == 0)
        assert(select('#', PlayGlueAmbience(6785, 4.0)) == 0)

        local function fails(text, call, ...)
            local ok, message = pcall(call, ...)
            assert(not ok and message:find(text, 1, true), tostring(message))
            assert(not message:find('bad argument', 1, true), message)
        end
        fails('Usage: GetLoginScreenBackground("highresbg", "lowresbg")', GetLoginScreenBackground, low)
        fails('Usage: SetUsesToken( 0 | 1 )', SetUsesToken)
        fails('Usage: SetSavedAccountName("accountName")', SetSavedAccountName, {})
        fails('Usage: PlayGlueMusic("SoundKit ID")', PlayGlueMusic)
        fails('Usage: PlayGlueAmbience("SoundKit ID", "(optional)fade in time")', PlayGlueAmbience, {})
        "#,
    )
    .unwrap();
}
