//! The Wrath and Mists `Blizzard_GuildBankUI` over the guild bank state.
#![cfg(any(feature = "client-wrath", feature = "client-mists"))]

use crate::common;
use common::panel_fixtures::{clear_recorded_lua_errors, recorded_lua_errors, setup_env};

/// 123g 45s 67c in the bank, 10g on the character, 5 Refreshing Spring Water
/// in the first slot and a leader rank with a 30g daily allowance.
const SETUP: &str = r#"
    A_Admin.SetGuildInfo("Vault Keepers", "Banker", 1)
    A_Admin.AddGuildBankTab("General", "Interface\\Icons\\INV_Misc_QuestionMark", true, true, -1, -1, false)
    A_Admin.AddGuildBankItem(1, 1, 159, 5)
    A_Admin.SetGuildBankMoney(1234567)
    A_Admin.SetGuildBankRankPermissions(1, 300000, {7,7,7,7,7,7}, {10,10,10,10,10,10}, false)
    A_Admin.SetMoney(100000)
    A_Admin.ClearBags()
    A_Admin.OpenGuildBank()
    assert(GuildBankFrame and GuildBankFrame:IsShown(), "guild bank did not open")
"#;

const SHOWN_VAULT: &str = r#"
    function ShownVault()
        return GuildBankMoneyFrameGoldButton:GetText() .. "/"
            .. GuildBankMoneyFrameSilverButton:GetText() .. "/"
            .. GuildBankMoneyFrameCopperButton:GetText()
    end
"#;

fn run(script: &'static str) {
    common::with_timeout(120, move || {
        let env = setup_env();
        clear_recorded_lua_errors(&env);
        env.exec(SHOWN_VAULT).unwrap();
        env.exec(SETUP).unwrap();
        env.exec(script).unwrap();
        let errors = recorded_lua_errors(&env);
        assert!(
            errors.is_empty(),
            "GuildBankUI errors: {}",
            errors.join("\n")
        );
    });
}

#[test]
fn every_tab_shows_over_the_supplied_bank() {
    run(r#"
        assert(ShownVault() == "123/45/67", ShownVault())
        assert(select(2, GetGuildBankItemInfo(1, 1)) == 5)
        GuildBankFrameTab2:Click()
        GuildBankFrameTab3:Click()
        GuildBankFrameTab4:Click()
        SetGuildBankText(1, "Potions on the left")
        QueryGuildBankText(1)
        assert(GetGuildBankText(1) == "Potions on the left")
        GuildBankFrameTab1:Click()
        HideUIPanel(GuildBankFrame)
        assert(not GuildBankFrame:IsShown())
    "#);
}

#[test]
fn deposit_and_withdrawal_move_money_within_the_allowance() {
    run(r#"
        assert(GetGuildBankWithdrawMoney() == 300000)
        DepositGuildBankMoney(5000)
        assert(GetMoney() == 95000 and GetGuildBankMoney() == 1239567)
        assert(ShownVault() == "123/95/67", ShownVault())
        WithdrawGuildBankMoney(4000)
        assert(GetMoney() == 99000 and GetGuildBankMoney() == 1235567)
        assert(GetGuildBankWithdrawMoney() == 296000)
        WithdrawGuildBankMoney(300000)
        assert(GetMoney() == 99000, "withdrawal beyond the allowance")
        DepositGuildBankMoney(500000)
        assert(GetMoney() == 99000, "deposit beyond the character's money")
    "#);
}

#[test]
fn items_move_from_the_bank_to_bags_and_back() {
    run(r#"
        AutoStoreGuildBankItem(1, 1)
        assert(select(2, GetGuildBankItemInfo(1, 1)) ~= 5)
        local pickup = (C_Container and C_Container.PickupContainerItem) or PickupContainerItem
        local found
        for slot = 1, 16 do
            if GetContainerItemID(0, slot) == 159 then found = slot end
        end
        assert(found, "withdrawn item is not in the backpack")
        pickup(0, found)
        PickupGuildBankItem(1, 2)
        assert(select(2, GetGuildBankItemInfo(1, 2)) == 5)
    "#);
}

/// The popup lists the question mark, then the item icons of the client.
#[cfg(feature = "client-mists")]
#[test]
fn the_tab_popup_saves_a_selected_item_icon() {
    run(r#"
        GuildBankTab1.Button:Click("RightButton")
        assert(GuildBankPopupFrame:IsVisible())
        local button = GuildBankPopupFrame.Buttons[2]
        assert(button:IsVisible() and button.Icon:GetTexture() == 132374)
        button:Click()
        GuildBankPopupFrame.OkayButton:Click()
        assert(select(2, GetGuildBankTabInfo(1)) == 132374)
        assert(GuildBankTab1.Button.IconTexture:GetTexture() == 132374)
    "#);
}

/// The popup of Wrath saves the index of the icon. Only the guild master opens it.
#[cfg(feature = "client-wrath")]
#[test]
fn the_wrath_tab_popup_saves_a_selected_item_icon() {
    run(r#"
        A_Admin.SetGuildInfo('Vault Keepers', 'Guild Leader', 1)
        A_Admin.SetGuildRoster(string.format([[ [
            {"name":"%s","guid":"%s","rankIndex":1,"online":true}
        ] ]], UnitName('player'), UnitGUID('player')))
        assert(GetNumMacroItemIcons() > 1000, GetNumMacroItemIcons())
        assert(GetMacroItemIconInfo(1) == "Interface\\Icons\\INV_Misc_QuestionMark")
        assert(GetMacroItemIconInfo(GetNumMacroItemIcons() + 1) == nil)
        local icon = GetMacroItemIconInfo(2)
        assert(type(icon) == "string" and icon ~= GetMacroItemIconInfo(3))
        GuildBankTab1Button:Click("RightButton")
        assert(GuildBankPopupFrame:IsVisible() and GuildBankPopupButton2:IsVisible())
        assert(GuildBankPopupButton2Icon:GetTexture() == icon)
        GuildBankPopupButton2:Click()
        GuildBankPopupOkayButton:Click()
        assert(select(2, GetGuildBankTabInfo(1)) == icon)
        assert(GuildBankTab1ButtonIconTexture:GetTexture() == icon)
    "#);
}

#[test]
fn hovering_a_vault_slot_shows_its_item() {
    run(r#"
        local button = GuildBankColumn1Button1
            or GuildBankFrame.Column1.Button1
        GameTooltip:Hide()
        button:GetScript('OnEnter')(button)
        assert(GameTooltip:IsShown())
        assert(GameTooltipTextLeft1:GetText() == "Refreshing Spring Water",
            GameTooltipTextLeft1:GetText())
    "#);
}
