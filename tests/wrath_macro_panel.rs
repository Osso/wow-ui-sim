//! The original Wrath macro panel creates, edits, shows and deletes macros.
#![cfg(feature = "client-wrath")]

use crate::common;

#[test]
fn macro_panel_creates_edits_and_deletes_a_character_macro() {
    let env = common::panel_fixtures::setup_env();
    env.state().borrow_mut().populate_shipped_scenario();
    env.exec(
        r#"
        ShowMacroFrame()
        assert(MacroButton1Name:GetText() == "Raid Beacon", "account macro of the scenario")
        MacroFrameTab2:Click()
        assert(MacroButton1Name:GetText() == "Crusader", "character macro of the scenario")

        MacroNewButton:Click()
        MacroPopupEditBox:SetText("Heal")
        MacroPopupButton2:Click()
        MacroPopupOkayButton:Click()
        local account, character = GetNumMacros()
        assert(account == 2 and character == 2, "new character macro")
        assert(MacroButton2Name:GetText() == "Heal" and MacroFrame.selectedMacro == 38)
        local _, icon = GetMacroInfo(38)
        assert(icon == GetMacroIconInfo(2), "icon of the picker")
        assert(MacroButton2Icon:GetTexture():lower() == icon:lower(), "visible icon")

        MacroFrameText:SetText("/cast Holy Light")
        MacroFrame.textChanged = 1
        MacroFrame_SaveMacro()
        assert(select(3, GetMacroInfo(38)) == "/cast Holy Light", "saved text")

        PickupMacro(38)
        assert(CursorHasMacro())
        ClearCursor()

        MacroFrame_DeleteMacro()
        assert(select(2, GetNumMacros()) == 1 and GetMacroInfo(38) == nil)
        assert(MacroFrameSelectedMacroName:GetText() == "Crusader", "selection moves up")
        "#,
    )
    .expect("macro panel");
}

#[test]
fn a_macro_on_the_action_bar_shows_its_name() {
    let env = common::panel_fixtures::setup_env();
    env.exec(
        r#"
        local id = CreateMacro("Heal", 1, "/say hello", 1)
        PickupMacro(id)
        PlaceAction(1)
        ActionButton_Update(ActionButton1)
        assert(ActionButton1Name:GetText() == "Heal", tostring(ActionButton1Name:GetText()))
        A_Admin.ClearActionSlot(1)
        ActionButton_Update(ActionButton1)
        assert(not ActionButton1Name:IsShown() or (ActionButton1Name:GetText() or "") == "")
        "#,
    )
    .expect("macro name on the button");
}
