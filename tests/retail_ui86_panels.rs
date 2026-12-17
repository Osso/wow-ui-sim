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
//!    placeholder publishing integer 0 (see spec; zero is not a
//!    native claim). The camera selector reaches it through the
//!    original illusion slot button after `ToggleCollectionsJournal(5)`.
#![cfg(all(feature = "gui", feature = "client-retail"))]

#[path = "common/prefork_full_ui_helpers.rs"]
mod prefork_full_ui_helpers;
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
    -- Original consumer path: ToggleCollectionsJournal(5) shows the
    -- Wardrobe frame; its small main-hand button carries an illusion
    -- transmogLocation (Blizzard_Wardrobe.lua:503). Clicking it runs
    -- WardrobeItemsCollectionSlotButtonMixin:OnClick (434-436) ->
    -- SetActiveSlot -> UpdateItems, where the illusion branch calls
    -- GetAppearanceCameraIDBySource (1056-1060). A recording wrapper
    -- proves the call happened; the counter is a second receipt.
    -- Seeded inputs are the existing admin fixtures only: a fallback
    -- weapon appearance (GetWeaponInfoForEnchant fallback arm) and a
    -- collected appearance for its source info. Zero is the simulator
    -- permanent 3D-gap placeholder, not a native claim.
    A_Admin.AddTransmogAppearance(990861, 14, 6948)
    A_Admin.SetCollectionObservation('{"wardrobeAcquisition":{"fallbackWeaponSourceId":990861}}')
    if A_Admin and A_Admin.SetManualClock then pcall(A_Admin.SetManualClock, 100) end
    C_AddOns.LoadAddOn("Blizzard_Collections")
    local cameraCalls, cameraValues = {}, {}
    local originalCamera = C_TransmogCollection.GetAppearanceCameraIDBySource
    assert(type(originalCamera) == "function", "GetAppearanceCameraIDBySource registered")
    C_TransmogCollection.GetAppearanceCameraIDBySource = function(sourceID, variation)
        table.insert(cameraCalls, sourceID)
        local value = originalCamera(sourceID, variation)
        assert(value ~= nil and type(value) == "number" and math.floor(value) == value,
            "GetAppearanceCameraIDBySource returns a non-nil integer, got " .. tostring(value))
        table.insert(cameraValues, value)
        return value
    end
    assert(A_Admin.GetTransmogCameraCallCount() == 0, "no camera query before the slot click")
    ToggleCollectionsJournal(5)
    assert(WardrobeCollectionFrame and WardrobeCollectionFrame:IsShown(),
        "wardrobe shown through the Collections opener")
    local function findIllusionButton(frame)
        for _, child in ipairs({frame:GetChildren()}) do
            local found = findIllusionButton(child)
            if found then return found end
        end
        if frame.transmogLocation and frame.transmogLocation:IsIllusion() then
            return frame
        end
        return nil
    end
    local illusionButton = findIllusionButton(WardrobeCollectionFrame)
    assert(illusionButton, "original illusion slot button exists")
    illusionButton:Click()
    assert(#cameraCalls >= 1,
        "illusion slot click queried the by-source camera: " .. #cameraCalls)
    assert(A_Admin.GetTransmogCameraCallCount() >= 1,
        "recorded camera calls: " .. tostring(A_Admin.GetTransmogCameraCallCount()))
    for _, value in ipairs(cameraValues) do
        assert(type(value) == "number" and math.floor(value) == value,
            "consumer camera value is an integer, got " .. tostring(value))
    end
"#;

prefork_full_ui_case! {
fn retail86_professions_frame_closes_without_survey_namespace_error(env: &WowLuaEnv) {
    prefork_full_ui_helpers::install_test_error_handler(env);
    let before = prefork_full_ui_helpers::drain_test_errors(env).len();
    env.exec(PROFESSIONS_CLOSE_SCRIPT).unwrap();
    let fresh = prefork_full_ui_helpers::drain_test_errors(env);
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
    prefork_full_ui_helpers::install_test_error_handler(&env);
    prefork_full_ui_helpers::drain_test_errors(&env);
    env
}

fn exec_and_assert_clean(env: &WowLuaEnv, script: &str, context: &str) {
    env.exec(script).unwrap();
    let errors = prefork_full_ui_helpers::drain_test_errors(env);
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
    exec_and_assert_clean(&env, TRIAL_SETUP_SCRIPT, "trial level-change callback");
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
    exec_and_assert_clean(&env, WARDROBE_CAMERA_SCRIPT, "by-source camera query");
}
