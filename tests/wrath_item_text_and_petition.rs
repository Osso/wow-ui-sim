//! The stock item text and petition frames of 3.3.5a open, turn a page and close.
#![cfg(feature = "client-wrath")]

use crate::common::action_bar_fixture::wrath_env;

#[test]
fn item_text_frame_turns_pages_and_closes() {
    wrath_env()
        .exec(
            r#"
            A_Admin.OpenItemText("Worn Letter", nil, "Mother", {"Dear child,", "Come home."}, false)
            assert(ItemTextFrame:IsShown() and ItemTextTitleText:GetText() == "Worn Letter")
            assert(ItemTextNextPageButton:IsShown() and not ItemTextPrevPageButton:IsShown())
            ItemTextNextPageButton:Click()
            assert(ItemTextGetPage() == 2 and ItemTextGetText() == "Come home.")
            local closed = 0
            local watcher = CreateFrame("Frame")
            watcher:RegisterEvent("ITEM_TEXT_CLOSED")
            watcher:SetScript("OnEvent", function() closed = closed + 1 end)
            HideUIPanel(ItemTextFrame)
            assert(closed == 1 and ItemTextGetItem() == nil and not ItemTextFrame:IsShown())
            assert(ItemTextIsFullPage == nil, "not a function of 3.3.5a")
            "#,
        )
        .unwrap();
}

#[test]
fn petition_frame_shows_the_charter_and_closes() {
    wrath_env()
        .exec(
            r#"
            A_Admin.OpenPetition("guild", "Night Watch", "Sign here.", 9, 9, "Aster", false, true, {"Birch"})
            assert(PetitionFrame:IsShown() and PetitionFrameCharterName:GetText() == "Night Watch")
            assert(PetitionFrameMasterName:GetText() == "Aster")
            assert(PetitionFrameMemberName1:GetText() == "Birch")
            assert(PetitionFrameMemberName2:GetText() == NOT_YET_SIGNED)
            HideUIPanel(PetitionFrame)
            assert(GetNumPetitionNames() == 0 and not PetitionFrame:IsShown())
            "#,
        )
        .unwrap();
}
