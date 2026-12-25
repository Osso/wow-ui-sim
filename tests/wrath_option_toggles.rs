//! The original Wrath display options read and change the cloak and helm state.
#![cfg(feature = "client-wrath")]

use crate::common;

#[test]
fn display_options_toggle_cloak_and_helm() {
    let env = common::panel_fixtures::setup_env();
    env.exec(
        r#"
        for _, item in ipairs({ "Cloak", "Helm" }) do
            local button = _G["InterfaceOptionsDisplayPanelShow" .. item]
            local showing = _G["Showing" .. item]
            assert(showing() == 1 and button:GetValue() == "1", item .. " starts shown")
            button:SetValue("0")
            assert(showing() == nil and button:GetValue() == "0", item .. " is hidden")
            assert(not button:GetChecked(), item .. " is not checked")
            button:SetValue("1")
            assert(showing() == 1 and button:GetChecked(), item .. " is shown again")
        end
        "#,
    )
    .expect("cloak and helm options");
}

#[test]
fn tutorials_language_filter_and_mouse_options_work() {
    let env = common::panel_fixtures::setup_env();
    env.exec(
        r#"
        InterfaceOptionsFrame:Show()
        InterfaceOptionsFrame_OpenToCategory(InterfaceOptionsHelpPanel)
        assert(InterfaceOptionsHelpPanelResetTutorials:IsEnabled() == 0, "nothing to reset")
        FlagTutorial(17)
        InterfaceOptionsHelpPanelResetTutorials:Hide()
        InterfaceOptionsHelpPanelResetTutorials:Show()
        assert(InterfaceOptionsHelpPanelResetTutorials:IsEnabled() == 1, "one tutorial seen")
        InterfaceOptionsHelpPanelResetTutorials:Click()
        assert(not IsTutorialFlagged(17), "tutorials reset")
        assert(GetCVar("showTutorials") == "1" and TutorialFrame:IsShown())
        assert(TutorialFrame.id == 42, "the button starts the first tutorial again")
        assert(TutorialFramePrevButton:IsEnabled() == 0 and TutorialFrameNextButton:IsEnabled() == 1)
        TutorialFrameNextButton:Click()
        assert(TutorialFrame.id == 2, "the next tutorial of the queue")
        TutorialFrameNextButton:Click()
        assert(TutorialFrame.id == 42, "the next seen tutorial")
        TutorialFramePrevButton:Click()
        assert(TutorialFrame.id == 2, "the previous seen tutorial")

        BNSetMatureLanguageFilter(false)
        assert(not BNGetMatureLanguageFilter() and GetCVar("profanityFilter") == "0")
        BNSetMatureLanguageFilter(true)
        assert(BNGetMatureLanguageFilter() and GetCVar("profanityFilter") == "1")

        DetectWowMouse()
        "#,
    )
    .expect("option panels");
    env.fire_event("WOW_MOUSE_NOT_FOUND").expect("event");
    env.exec(r#"assert(StaticPopup_Visible("WOW_MOUSE_NOT_FOUND"), "message box")"#)
        .expect("mouse message");
}
