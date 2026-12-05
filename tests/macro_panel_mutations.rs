#![cfg(any(feature = "client-retail", feature = "client-wowforever"))]

use wow_ui_sim::lua_api::WowLuaEnv;

fn open_macro_panel() -> WowLuaEnv {
    let env = crate::common::panel_fixtures::setup_env();
    env.exec(r#"
        A_Admin.SetMacroRows([=[[{"name":"RaidPlan","icon":"134400","body":"/say ready"},
          {"name":"RaidWait","icon":"134331","body":"/say wait"},
          {"name":"RaidGo","icon":"134400","body":"/say go"}]]=])
        A_Admin.SetMacroIconCatalog([[{"looseSpells":[],"looseItems":[],"spells":[134331,134400],"items":[]}]])
        assert(not C_AddOns.IsAddOnLoaded('Blizzard_MacroUI'))
        ShowMacroFrame()
        assert(C_AddOns.IsAddOnLoaded('Blizzard_MacroUI') and MacroFrame:IsVisible())
        assert(MacroFrameSelectedMacroName:GetText() == 'RaidPlan')
    "#).unwrap();
    env
}

#[test]
fn original_delete_confirmation_keeps_surviving_macros_visible() {
    let env = open_macro_panel();
    env.exec(r#"
        A_Admin.SetMacroActionSlot(201, 1)
        A_Admin.SetMacroActionSlot(202, 3)
        local function deleteSelected(name, body, count)
            assert(MacroDeleteButton:IsEnabled())
            MacroDeleteButton:Click()
            local popup = assert(StaticPopup_FindVisible('CONFIRM_DELETE_SELECTED_MACRO'))
            popup:GetButton1():Click()
            assert(MacroFrame.MacroSelector.numMacros == count)
            assert(MacroFrameSelectedMacroName:GetText() == name)
            assert(MacroFrameText:GetText() == body)
        end
        deleteSelected('RaidWait', '/say wait', 2)
        local function visible(name)
            for button in MacroFrame.MacroSelector:EnumerateButtons() do
                if button:IsVisible() and button.Name:GetText() == name then return true end
            end
        end
        assert(visible('RaidWait') and visible('RaidGo') and not visible('RaidPlan'))
        assert(not HasAction(201))
        assert(select(2, GetActionInfo(202)) == 2 and C_ActionBar.GetActionText(202) == 'RaidGo')
        deleteSelected('RaidGo', '/say go', 1)
        assert(select(2, GetActionInfo(202)) == 1 and C_ActionBar.GetActionText(202) == 'RaidGo')
    "#).unwrap();
}

#[test]
fn original_icon_dialog_refreshes_renamed_macro_details() {
    let env = open_macro_panel();
    env.exec(MACRO_EDIT_ACTION).unwrap();
}

const MACRO_EDIT_ACTION: &str = r#"
        local selected = MacroFrame.SelectedMacroButton
        selected:GetScript("OnDragStart")(selected)
        local action = ActionButton12
        action:GetScript("OnReceiveDrag")(action)
        assert(action.Name:GetText() == "RaidPlan")
        local function rename(name, icon)
            assert(MacroEditButton:IsEnabled())
            MacroEditButton:Click()
            assert(MacroPopupFrame:IsVisible())
            MacroPopupFrame.BorderBox.IconSelectorEditBox:SetText(name)
            for button in MacroPopupFrame.IconSelector:EnumerateButtons() do
                if tonumber(button:GetIconTexture()) == icon then button:Click(); break end
            end
            assert(tonumber(MacroPopupFrame.BorderBox.SelectedIconArea.SelectedIconButton:GetIconTexture()) == icon)
            local okay = MacroPopupFrame.BorderBox.OkayButton or MacroPopupFrame.OkayButton
            assert(okay:IsEnabled())
            okay:Click()
            assert(not MacroPopupFrame:IsShown())
            assert(MacroFrameSelectedMacroName:GetText() == name)
            assert(MacroFrameText:GetText() == '/say ready')
            assert(tonumber(MacroFrame.SelectedMacroButton.Icon:GetTexture()) == icon)
            assert(action.Name:GetText() == name)
            assert(tonumber(action.icon:GetTexture()) == icon)
        end
        rename('RenamedPlan', 134331)
        rename('NextPlan', 134400)
    "#;
