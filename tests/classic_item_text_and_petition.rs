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

#[test]
fn sign_button_adds_the_player_to_the_charter_once() {
    stock_env()
        .exec(
            r#"
            A_Admin.OpenPetition("guild", "Night Watch", "", 9, 9, "Aster", false, true, {"Birch"})
            assert(PetitionFrameSignButton:IsShown() and PetitionFrameSignButton:IsEnabled())
            PetitionFrameSignButton:Click()
            assert(PetitionFrameMemberName2:GetText() == UnitName("player"))
            assert(not CanSignPetition() and GetNumPetitionNames() == 2)
            PetitionFrameSignButton:Click()
            assert(GetNumPetitionNames() == 2)
            "#,
        )
        .unwrap();
}

#[test]
fn rename_dialog_renames_the_charter_of_its_owner() {
    stock_env()
        .exec(
            r#"
            local function dialog_parts()
                local dialog = StaticPopup_FindVisible("RENAME_GUILD")
                assert(dialog, "the rename button opens the dialog")
                if dialog.GetEditBox then return dialog:GetEditBox(), dialog:GetButton1() end
                return _G[dialog:GetName() .. "EditBox"], _G[dialog:GetName() .. "Button1"]
            end
            A_Admin.OpenPetition("guild", "Night Watch", "", 9, 9, UnitName("player"), true, false, {},
                "Item-0-00000001")
            PetitionFrameRenameButton:Click()
            local edit_box, accept = dialog_parts()
            edit_box:SetText("Day Watch")
            accept:Click()
            assert(not StaticPopup_FindVisible("RENAME_GUILD"))
            assert(select(2, GetPetitionInfo()) == "Day Watch")
            assert(PetitionFrameCharterName:GetText() == "Day Watch")
            "#,
        )
        .unwrap();
}
