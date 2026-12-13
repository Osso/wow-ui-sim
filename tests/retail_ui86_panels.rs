//! Lane retail-ui86: Retail visible-panel defects found by headless audit.
//!
//! 1. Professions: closing the original Professions frame runs
//!    `ProfessionsMixin:OnHide` ->
//!    `C_WowSurvey.TriggerSurveyServe(Enum.SurveyDeliveryMoment.ProfessionTable)`
//!    (`Blizzard_Professions/Blizzard_ProfessionsFrame.lua:489`). The
//!    documented namespace (`WowSurveyDocumentation.lua`, Environment "All") was
//!    never registered, so the normal close path errors. Serve calls are
//!    recorded in sim state. VERIFIED (clean-room retail-ui87 Q1): retained
//!    native text shows no client-side `SURVEY_DELIVERED` dispatch — only a
//!    conditional packet submit — so delivery is a host-pended queue
//!    (`A_Admin.SetSurveyPending`) consumed by `OpenSurvey`, never fired
//!    synchronously from the serve call. Synchronous timing remains UNKNOWN.
//! 2. Expansion trial: the original checkpoint dialog button runs
//!    `ExpansionTrialCheckPointDialogMixin:OnButtonClick` ->
//!    `C_ExpansionTrial.OnTrialLevelUpDialogClicked()`
//!    (`Blizzard_ExpansionTrial/Mainline/Blizzard_ExpansionTrial.lua:115`), and
//!    its level/campaign callbacks call `OnTrialLevelUpDialogShown()`
//!    (lines 158/167/175). Both documented functions were unregistered.
//!    Clicks/shown notifications are recorded in sim state; native telemetry
//!    payloads remain UNKNOWN. VERIFIED (clean-room retail-ui87 Q2): both
//!    functions forward to distinct external trial-dialog actions; what
//!    those actions record is UNKNOWN, so only the events are recorded.
//! 3. Wardrobe: `WardrobeCollectionFrameMixin:UpdateUsableAppearances`
//!    defers to `C_TransmogCollection.UpdateUsableAppearances()`
//!    (`Blizzard_Collections/Mainline/Blizzard_Wardrobe.lua:351`, reached from
//!    the frame's PLAYER_LEVEL_UP handler at line 161), and tile refresh calls
//!    `C_TransmogCollection.GetAppearanceCameraIDBySource(sourceID, variation)`
//!    (`Blizzard_Transmog/Blizzard_TransmogTemplates.lua:1129`,
//!    `Blizzard_Wardrobe.lua:1060`). Both were unregistered. The update
//!    recomputes each known source's usable flag from the existing appearance
//!    model. VERIFIED (clean-room retail-ui87 Q3): both camera functions
//!    publish an integer on every admitted path (no nil path); unknown
//!    source yields zero INFERRED (mirroring the plain variant's
//!    missing-group zero). Equality with `GetAppearanceCameraID` on the
//!    source's visual ID is UNKNOWN and not asserted. Native camera IDs
//!    remain UNKNOWN beyond the seeded appearance row.
#![cfg(all(feature = "gui", feature = "client-retail"))]

#[path = "common/prefork_full_ui_preload.rs"]
mod prefork_full_ui_preload;

#[path = "common/selected_game_ui.rs"]
mod selected_game_ui;

use wow_ui_sim::lua_api::WowLuaEnv;

prefork_full_ui_case! {
fn retail86_professions_frame_closes_without_survey_namespace_error(env: &WowLuaEnv) {
    prefork_full_ui_preload::install_test_error_handler(env);
    let before = prefork_full_ui_preload::drain_test_errors(env).len();
    env.exec(
        r#"
        if A_Admin and A_Admin.SetManualClock then pcall(A_Admin.SetManualClock, 100) end
        local hits = 0
        local listener = CreateFrame("Frame", "UI86SurveyListenerClose")
        listener:RegisterEvent("SURVEY_DELIVERED")
        listener:SetScript("OnEvent", function(self, event)
            if event == "SURVEY_DELIVERED" then hits = hits + 1 end
        end)
        ShowProfessionsFrame()
        assert(ProfessionsFrame and ProfessionsFrame:IsShown(),
            'professions frame shown through its bootstrap opener')
        HideUIPanel(ProfessionsFrame)
        assert(not ProfessionsFrame:IsShown(), 'professions frame closed')
        assert(hits == 0, 'no survey is pending, so no delivery event may fire')
        "#,
    )
    .unwrap();
    let fresh = prefork_full_ui_preload::drain_test_errors(env);
    let fresh = &fresh[before.min(fresh.len())..];
    assert!(
        fresh.is_empty(),
        "closing Professions must not error: {}",
        fresh.join(" | ")
    );
}
}

#[test]
fn retail86_wow_survey_records_serve_moment_and_serves_only_when_pended() {
    let env = selected_game_ui::load_selected_game_ui("", &[]);
    env.exec(
        r#"
        if A_Admin and A_Admin.SetManualClock then pcall(A_Admin.SetManualClock, 100) end
        assert(type(C_WowSurvey) == 'table', 'C_WowSurvey namespace registered')
        assert(type(C_WowSurvey.TriggerSurveyServe) == 'function', 'TriggerSurveyServe registered')
        assert(type(C_WowSurvey.OpenSurvey) == 'function', 'OpenSurvey registered')
        local hits = 0
        local listener = CreateFrame("Frame", "UI86SurveyListenerServe")
        listener:RegisterEvent("SURVEY_DELIVERED")
        listener:SetScript("OnEvent", function(self, event)
            if event == "SURVEY_DELIVERED" then hits = hits + 1 end
        end)
        local ok, err = pcall(C_WowSurvey.TriggerSurveyServe, Enum.SurveyDeliveryMoment.QuestTurnIn)
        assert(ok, 'TriggerSurveyServe(QuestTurnIn) must not error: ' .. tostring(err))
        assert(hits == 0, 'serve request without a pending survey must not deliver')
        assert(A_Admin.GetLastSurveyServeMoment() == Enum.SurveyDeliveryMoment.QuestTurnIn,
            'serve moment recorded: ' .. tostring(A_Admin.GetLastSurveyServeMoment()))
        A_Admin.SetSurveyPending(true)
        C_WowSurvey.TriggerSurveyServe(Enum.SurveyDeliveryMoment.ChestLooted)
        assert(hits == 0, 'serve must not fire SURVEY_DELIVERED synchronously')
        assert(A_Admin.GetLastSurveyServeMoment() == Enum.SurveyDeliveryMoment.ChestLooted,
            'latest serve moment recorded')
        assert(A_Admin.GetSurveyOpenCount() == 0, 'no survey opened yet')
        C_WowSurvey.OpenSurvey()
        assert(hits == 1, 'opening consumes the pending survey and delivers it')
        assert(A_Admin.GetSurveyOpenCount() == 1, 'OpenSurvey recorded')
        C_WowSurvey.OpenSurvey()
        assert(hits == 1, 'second open with nothing pending delivers nothing')
        local badOk = pcall(C_WowSurvey.TriggerSurveyServe)
        assert(not badOk, 'missing delivery moment is an error')
        "#,
    )
    .unwrap();
}

#[test]
fn retail86_expansion_trial_dialog_button_completes_through_original_click() {
    let env = selected_game_ui::load_selected_game_ui("", &[]);
    env.exec(
        r#"
        if A_Admin and A_Admin.SetManualClock then pcall(A_Admin.SetManualClock, 100) end
        assert(type(C_ExpansionTrial) == 'table', 'C_ExpansionTrial namespace registered')
        assert(type(C_ExpansionTrial.OnTrialLevelUpDialogClicked) == 'function',
            'OnTrialLevelUpDialogClicked registered')
        assert(type(C_ExpansionTrial.OnTrialLevelUpDialogShown) == 'function',
            'OnTrialLevelUpDialogShown registered')
        C_AddOns.LoadAddOn("Blizzard_ExpansionTrial")
        local dialog = assert(ExpansionTrialCheckPointDialog, 'original trial dialog loaded')
        assert(A_Admin.GetExpansionTrialDialogClickCount() == 0, 'no clicks recorded yet')
        assert(A_Admin.GetExpansionTrialDialogShownCount() == 0, 'no shown notices recorded yet')
        dialog:ShowDialogType(ExpansionTrialCheckPointDialogMixin.ReachedLevelLimit)
        assert(dialog:IsShown(), 'trial dialog shown through ShowDialogType')
        local script = dialog.Button:GetScript("OnClick")
        assert(type(script) == 'function', 'original button OnClick script present')
        local ok, err = pcall(script, dialog.Button, "LeftButton")
        assert(ok, 'original button click path must not error: ' .. tostring(err))
        assert(A_Admin.GetExpansionTrialDialogClickCount() == 1,
            'click recorded: ' .. tostring(A_Admin.GetExpansionTrialDialogClickCount()))
        C_ExpansionTrial.OnTrialLevelUpDialogShown()
        assert(A_Admin.GetExpansionTrialDialogShownCount() == 1,
            'shown notice recorded: ' .. tostring(A_Admin.GetExpansionTrialDialogShownCount()))
        "#,
    )
    .unwrap();
}

#[test]
fn retail86_expansion_trial_level_up_event_reports_dialog_shown() {
    let env = selected_game_ui::load_selected_game_ui("", &[]);
    env.exec(
        r#"
        if A_Admin and A_Admin.SetManualClock then pcall(A_Admin.SetManualClock, 100) end
        A_Admin.SetAccountType({accountType = 0, restricted = false, expansionTrial = true,
            expansionTrialExpiry = 100000, restrictedLevel = 0, restrictedMoney = 0})
        local limit = GameLimitedMode_GetLevelLimit()
        A_Admin.SetPlayerLevel(limit)
        C_AddOns.LoadAddOn("Blizzard_ExpansionTrial")
        assert(A_Admin.GetExpansionTrialDialogShownCount() == 0, 'no shown notices before level-up')
        A_Admin.FireEvent("PLAYER_LEVEL_CHANGED", "player", limit, limit - 1, true)
        assert(A_Admin.GetExpansionTrialDialogShownCount() == 1,
            'level-up callback reports dialog shown once: '
                .. tostring(A_Admin.GetExpansionTrialDialogShownCount()))
        "#,
    )
    .unwrap();
}

#[test]
fn retail86_wardrobe_level_up_refresh_and_source_camera_query() {
    let env = selected_game_ui::load_selected_game_ui("", &[]);
    env.exec(
        r#"
        A_Admin.AddTransmogAppearance(990861, 1, 6948)
        assert(C_TransmogCollection.GetAppearanceCameraIDBySource(990861) == 0,
            'seeded source camera id follows the appearance model')
        assert(C_TransmogCollection.GetAppearanceCameraIDBySource(999999999) == 0,
            'unknown source camera id miss')
        assert(C_TransmogCollection.PlayerKnowsSource(990861) == false,
            'appearance starts not known before the usable refresh')
        C_AddOns.LoadAddOn("Blizzard_Collections")
        assert(type(WardrobeCollectionFrame) == 'table', 'original wardrobe frame loaded')
        if A_Admin and A_Admin.SetManualClock then pcall(A_Admin.SetManualClock, 100) end
        local ok, err = pcall(function() WardrobeCollectionFrame:UpdateUsableAppearances() end)
        assert(ok, 'wardrobe usable-appearances entry must not error: ' .. tostring(err))
        if A_Admin and A_Admin.AdvanceTime then pcall(A_Admin.AdvanceTime, 1) end
        assert(C_TransmogCollection.PlayerKnowsSource(990861) == true,
            'usable refresh marks the seeded source known')
        "#,
    )
    .unwrap();
}
