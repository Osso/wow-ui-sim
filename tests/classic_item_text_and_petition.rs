//! The stock item text and petition frames of the Classic clients open, turn a page and close.
#![cfg(any(
    feature = "client-wrath",
    feature = "client-mists",
    feature = "client-era",
    feature = "client-anniversary"
))]

#[cfg(feature = "client-wrath")]
use crate::common::action_bar_fixture::wrath_env as stock_env;
#[cfg(not(feature = "client-wrath"))]
use crate::common::panel_fixtures::started_panel_env as stock_env;

#[test]
fn item_text_frame_turns_pages_and_closes() {
    stock_env()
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
            assert((ItemTextIsFullPage == nil) == (WOW_PROJECT_ID == nil), "3.3.5a does not have it")
            "#,
        )
        .unwrap();
}

#[test]
fn petition_frame_shows_the_charter_and_closes() {
    stock_env()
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
