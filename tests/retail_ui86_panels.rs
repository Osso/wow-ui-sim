//! Lane retail-ui86: Retail visible-panel defects found by headless audit.
//!
//! 1. Professions: closing the original Professions frame runs
//!    `ProfessionsMixin:OnHide` ->
//!    `C_WowSurvey.TriggerSurveyServe(Enum.SurveyDeliveryMoment.ProfessionTable)`
//!    (`Blizzard_Professions/Blizzard_ProfessionsFrame.lua:489`). Serve
//!    moments are recorded in sim state. VERIFIED (clean-room retail-ui87
//!    Q1): retained native text shows no client-side `SURVEY_DELIVERED`
//!    dispatch, so neither survey function fires that event here.
//! 2. Expansion trial: the checkpoint dialog's level callback shows the
//!    dialog and calls `C_ExpansionTrial.OnTrialLevelUpDialogShown()`
//!    (`Blizzard_ExpansionTrial.lua:158`); its button `OnClick` runs
//!    `OnButtonClick` -> `OnTrialLevelUpDialogClicked()` (line 115).
//!    Both are recorded in sim state; native telemetry remains UNKNOWN.
//! 3. Wardrobe: shown through `ToggleCollectionsJournal(5)`, the frame
//!    registers `PLAYER_LEVEL_UP` in `OnShow` (`Blizzard_Wardrobe.lua:200`);
//!    its handler defers to `C_TransmogCollection.UpdateUsableAppearances()`
//!    (line 351) via `C_Timer.After(0)`. That refresh is a recorded no-op:
//!    it mutates no collected/known state. The by-source camera query
//!    (lines 1060, TransmogTemplates:1129) is a permanent 3D-gap
//!    placeholder publishing integer 0 (see spec).
#![cfg(all(feature = "gui", feature = "client-retail"))]

#[path = "common/prefork_full_ui_preload.rs"]
mod prefork_full_ui_preload;

#[path = "common/selected_game_ui.rs"]
mod selected_game_ui;

use wow_ui_sim::lua_api::WowLuaEnv;

const PROFESSIONS_CLOSE_SCRIPT: &str = r#"
    if A_Admin and A_Admin.SetManualClock then pcall(A_Admin.SetManualClock, 100) end
    local hits = 0
    local listener = CreateFrame("Frame", "UI86SurveyListenerClose")
    listener:RegisterEvent("SURVEY_DELIVERED")
    listener:SetScript("OnEvent", function(self, event)
        if event == "SURVEY_DELIVERED" then hits = hits + 1 end
    end)
    ShowProfessionsFrame()
    assert(ProfessionsFrame and ProfessionsFrame:IsShown(),
        "professions frame shown through its bootstrap opener")
    HideUIPanel(ProfessionsFrame)
    assert(not ProfessionsFrame:IsShown(), "professions frame closed")
    assert(hits == 0, "closing professions must not fire SURVEY_DELIVERED")
    assert(A_Admin.GetLastSurveyServeMoment() == Enum.SurveyDeliveryMoment.ProfessionTable,
        "close path recorded the ProfessionTable serve: "
            .. tostring(A_Admin.GetLastSurveyServeMoment()))
"#;

const SURVEY_POPUP_SCRIPT: &str = r#"
    if A_Admin and A_Admin.SetManualClock then pcall(A_Admin.SetManualClock, 100) end
    assert(type(C_WowSurvey) == "table", "C_WowSurvey namespace registered")
    assert(type(C_WowSurvey.TriggerSurveyServe) == "function", "TriggerSurveyServe registered")
    assert(type(C_WowSurvey.OpenSurvey) == "function", "OpenSurvey registered")
    local hits = 0
    local listener = CreateFrame("Frame", "UI86SurveyListenerPopup")
    listener:RegisterEvent("SURVEY_DELIVERED")
    listener:SetScript("OnEvent", function(self, event)
        if event == "SURVEY_DELIVERED" then hits = hits + 1 end
    end)
    assert(A_Admin.GetSurveyOpenCount() == 0, "no survey opened yet")
    C_AddOns.LoadAddOn("Blizzard_WowSurveyUI")
    local dialog = assert(StaticPopup_Show("WOW_SURVEY"), "WOW_SURVEY popup shown")
    dialog:GetButton1():Click()
    assert(hits == 0, "opening a survey must not fire SURVEY_DELIVERED")
    assert(A_Admin.GetSurveyOpenCount() == 1,
        "OpenSurvey recorded through the popup button: " .. tostring(A_Admin.GetSurveyOpenCount()))
    local ok = pcall(C_WowSurvey.TriggerSurveyServe)
    assert(not ok, "missing delivery moment is an error")
"#;

const TRIAL_SETUP_SCRIPT: &str = r#"
    if A_Admin and A_Admin.SetManualClock then pcall(A_Admin.SetManualClock, 100) end
    assert(type(C_ExpansionTrial.OnTrialLevelUpDialogClicked) == "function",
        "OnTrialLevelUpDialogClicked registered")
    assert(type(C_ExpansionTrial.OnTrialLevelUpDialogShown) == "function",
        "OnTrialLevelUpDialogShown registered")
    A_Admin.SetAccountType({accountType = 0, restricted = false, expansionTrial = true,
        expansionTrialExpiry = 100000, restrictedLevel = 0, restrictedMoney = 0})
    local limit = GameLimitedMode_GetLevelLimit()
    A_Admin.SetPlayerLevel(limit)
    C_AddOns.LoadAddOn("Blizzard_ExpansionTrial")
    UI86TrialDialog = assert(ExpansionTrialCheckPointDialog, "original trial dialog loaded")
    local dialog = UI86TrialDialog
    assert(A_Admin.GetExpansionTrialDialogShownCount() == 0, "no shown notices before level change")
    assert(A_Admin.GetExpansionTrialDialogClickCount() == 0, "no clicks before the button press")
    A_Admin.FireEvent("PLAYER_LEVEL_CHANGED", limit - 1, limit, true)
"#;

const TRIAL_CLICK_SCRIPT: &str = r#"
    local dialog = UI86TrialDialog
    assert(dialog:IsShown(), "trial dialog shown through its level-change callback")
    assert(A_Admin.GetExpansionTrialDialogShownCount() == 1,
        "shown notice recorded by the callback: "
            .. tostring(A_Admin.GetExpansionTrialDialogShownCount()))
    dialog.Button:Click()
    assert(A_Admin.GetExpansionTrialDialogClickCount() == 1,
        "click recorded through the original button: "
            .. tostring(A_Admin.GetExpansionTrialDialogClickCount()))
"#;

const WARDROBE_SCRIPT: &str = r#"
    A_Admin.AddTransmogAppearance(990861, 1, 6948)
    A_Admin.AddTransmog(990861)
    A_Admin.RemoveTransmog(990861)
    assert(C_TransmogCollection.PlayerHasTransmog(990861) == false,
        "removed source is not collected")
    assert(C_TransmogCollection.PlayerKnowsSource(990861) == false,
        "knows-source is false before the refresh (base behavior)")
    assert(A_Admin.GetTransmogUsableRefreshCount() == 0, "no usable refresh yet")
    if A_Admin and A_Admin.SetManualClock then pcall(A_Admin.SetManualClock, 100) end
    C_AddOns.LoadAddOn("Blizzard_Collections")
    ToggleCollectionsJournal(5)
    assert(WardrobeCollectionFrame and WardrobeCollectionFrame:IsShown(),
        "wardrobe shown through the Collections opener")
    A_Admin.FireEvent("PLAYER_LEVEL_UP", 10, 0, 0, 0, 0, 0, 0, 0, 0)
    if A_Admin and A_Admin.AdvanceTime then pcall(A_Admin.AdvanceTime, 1) end
    assert(A_Admin.GetTransmogUsableRefreshCount() == 1,
        "usable refresh recorded once: " .. tostring(A_Admin.GetTransmogUsableRefreshCount()))
    assert(C_TransmogCollection.PlayerHasTransmog(990861) == false,
        "usable refresh must not re-add a removed source")
    assert(C_TransmogCollection.PlayerKnowsSource(990861) == false,
        "knows-source keeps base behavior after the refresh")
"#;

const WARDROBE_CAMERA_SCRIPT: &str = r#"
    A_Admin.AddTransmogAppearance(990861, 1, 6948)
    local known = C_TransmogCollection.GetAppearanceCameraIDBySource(990861)
    assert(type(known) == "number",
        "known source publishes an integer camera id, got " .. type(known))
    local unknown = C_TransmogCollection.GetAppearanceCameraIDBySource(999999999)
    assert(type(unknown) == "number", "unknown source publishes an integer camera id")
    assert(unknown == 0, "unknown source camera miss is the inferred zero")
"#;

prefork_full_ui_case! {
fn retail86_professions_frame_closes_without_survey_namespace_error(env: &WowLuaEnv) {
    prefork_full_ui_preload::install_test_error_handler(env);
    let before = prefork_full_ui_preload::drain_test_errors(env).len();
    env.exec(PROFESSIONS_CLOSE_SCRIPT).unwrap();
    let fresh = prefork_full_ui_preload::drain_test_errors(env);
    let fresh = &fresh[before.min(fresh.len())..];
    assert!(
        fresh.is_empty(),
        "closing Professions must not error: {}",
        fresh.join(" | ")
    );
}
}

fn load_retail_ui86_env() -> WowLuaEnv {
    let env = selected_game_ui::load_selected_game_ui("", &[]);
    prefork_full_ui_preload::install_test_error_handler(&env);
    prefork_full_ui_preload::drain_test_errors(&env);
    env
}

fn exec_and_assert_clean(env: &WowLuaEnv, script: &str, context: &str) {
    env.exec(script).unwrap();
    let errors = prefork_full_ui_preload::drain_test_errors(env);
    assert!(
        errors.is_empty(),
        "{context} must not error: {}",
        errors.join(" | ")
    );
}

#[test]
fn retail86_wow_survey_opens_through_wow_survey_popup_without_delivery() {
    let env = load_retail_ui86_env();
    exec_and_assert_clean(&env, SURVEY_POPUP_SCRIPT, "WOW_SURVEY popup open path");
}

#[test]
fn retail86_expansion_trial_dialog_button_completes_through_original_click() {
    let env = load_retail_ui86_env();
    env.exec(TRIAL_SETUP_SCRIPT).unwrap();
    exec_and_assert_clean(&env, TRIAL_CLICK_SCRIPT, "trial dialog button click");
}

#[test]
fn retail86_expansion_trial_level_up_event_reports_dialog_shown() {
    let env = load_retail_ui86_env();
    exec_and_assert_clean(
        &env,
        TRIAL_SETUP_SCRIPT,
        "trial level-change callback",
    );
    let shown = env
        .eval::<i32>(
            "return ExpansionTrialCheckPointDialog:IsShown() and A_Admin.GetExpansionTrialDialogShownCount() or 0",
        )
        .unwrap_or(0);
    assert_eq!(shown, 1, "dialog shown once with one shown notice recorded");
}

#[test]
fn retail86_wardrobe_level_up_refresh_records_without_mutating_ownership() {
    let env = load_retail_ui86_env();
    exec_and_assert_clean(&env, WARDROBE_SCRIPT, "wardrobe PLAYER_LEVEL_UP refresh");
}

#[test]
fn retail86_wardrobe_source_camera_query_publishes_integer() {
    let env = load_retail_ui86_env();
    exec_and_assert_clean(
        &env,
        WARDROBE_CAMERA_SCRIPT,
        "by-source camera query",
    );
}
