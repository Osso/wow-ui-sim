//! The Mists `Blizzard_ItemUpgradeUI` over supplied upgrade previews.
#![cfg(feature = "client-mists")]

use crate::common;
use common::panel_fixtures::{clear_recorded_lua_errors, recorded_lua_errors, setup_env};

/// Gnoll Casting Gloves at item level 476 with two 4-level upgrades for 250
/// Valor each, and 300 Valor on the character (30000 as stored).
const SETUP: &str = r#"
    A_Admin.ClearBags()
    A_Admin.AddBagItem(0, 1, 892, 1)
    A_Admin.SetCurrencyQuantity(396, 30000)
    local function rank(level, step, cost)
        return string.format('{"upgradeLevel":%d,"itemLevelIncrement":%d,"displayQuality":2,'
            .. '"levelStats":[{"displayString":"Spirit","statValue":%d}],'
            .. '"currencyCostsToUpgrade":[{"currencyID":396,"cost":%d}]}', level, step, level, cost)
    end
    A_Admin.SetItemUpgradePreview(892, string.format(
        '{"currentItemLevel":476,"isPvpItemLevel":false,"info":{"iconID":132961,'
        .. '"name":"Gnoll Casting Gloves","displayQuality":2,"currUpgrade":0,"maxUpgrade":2,'
        .. '"upgradeLevelInfos":[%s,%s,%s]}}',
        rank(476, 0, 0), rank(476, 4, 250), rank(480, 4, 250)))
    local location = ItemLocation:CreateFromBagAndSlot(0, 1)
    A_Admin.SetItemUpgradeEligibility(location, true)
    A_Admin.OpenItemUpgrade()
    assert(ItemUpgradeFrame and ItemUpgradeFrame:IsShown(), "item upgrade did not open")
    C_Container.PickupContainerItem(0, 1)
    ItemUpgradeFrame.ItemButton:Click()
    function Valor() return C_CurrencyInfo.GetCurrencyInfo(396).quantity end
    function Upgrade()
        ItemUpgradeFrameUpgradeButton:Click()
        local popup = StaticPopup_Visible("CONFIRM_UPGRADE_ITEM")
        assert(popup, "no confirmation")
        _G[popup]:GetButton1():Click()
    end
"#;

fn run(script: &'static str) {
    common::with_timeout(120, move || {
        let env = setup_env();
        clear_recorded_lua_errors(&env);
        env.exec(SETUP).unwrap();
        env.exec(script).unwrap();
        let errors = recorded_lua_errors(&env);
        assert!(
            errors.is_empty(),
            "ItemUpgradeUI errors: {}",
            errors.join("\n")
        );
    });
}

#[test]
fn a_placed_item_shows_its_ranks_and_price() {
    run(r#"
        assert(ItemUpgradeFrame.ItemButton.ItemName:GetText():find("Gnoll Casting Gloves"))
        assert(ItemUpgradeFrame.UpgradeStatus:GetText() == "0/2")
        assert(ItemUpgradeFrame.ItemButton.Cost.Amount:GetText() == "250")
        assert(ItemUpgradeFrameMoneyFrame.Currency.count:GetText() == "300")
        assert(ItemUpgradeFrame.LeftItemLevel.iLvlText:GetText() == "476")
        assert(ItemUpgradeFrame.RightItemLevel.iLvlText:GetText() == "480")
        assert(ItemUpgradeFrameUpgradeButton:IsEnabled())
        assert(GetContainerItemID(0, 1) == 892, "item left the bag")
    "#);
}

#[test]
fn an_upgrade_charges_valor_and_an_unaffordable_one_does_nothing() {
    run(r#"
        Upgrade()
        assert(Valor() == 50, Valor())
        assert(ItemUpgradeFrame.UpgradeStatus:GetText() == "1/2")
        assert(ItemUpgradeFrame.LeftItemLevel.iLvlText:GetText() == "480")
        assert(not ItemUpgradeFrameUpgradeButton:IsEnabled(), "50 Valor cannot pay 250")
        C_ItemUpgrade.UpgradeItem(1)
        assert(Valor() == 50 and ItemUpgradeFrame.UpgradeStatus:GetText() == "1/2")
        HideUIPanel(ItemUpgradeFrame)
        assert(C_ItemUpgrade.GetItemUpgradeItemInfo() == nil)
    "#);
}

/// Each rank row holds the difference to the previous rank (the client data's
/// cumulative 0, 4, 8 become 0, 4, 4): two ranks add 8 item levels, not 12.
#[test]
fn two_ranks_add_the_sum_of_their_increments() {
    run(r#"
        A_Admin.SetCurrencyQuantity(396, 50000)
        C_ItemUpgrade.UpgradeItem(2)
        assert(Valor() == 0, Valor())
        local location = ItemLocation:CreateFromBagAndSlot(0, 1)
        local level = C_Item.GetCurrentItemLevel(location)
        assert(level == 484, level)
        assert(ItemUpgradeFrame.UpgradeStatus:GetText() == "2/2")
        assert(ItemUpgradeFrame.LeftItemLevel.iLvlText:GetText() == "484")
    "#);
}

#[test]
fn hovering_the_placed_item_and_the_currency_shows_their_tooltips() {
    run(r#"
        local button = ItemUpgradeFrame.ItemButton
        GameTooltip:Hide()
        button:GetScript('OnEnter')(button)
        assert(GameTooltip:IsShown())
        assert(GameTooltipTextLeft1:GetText() == "Gnoll Casting Gloves",
            GameTooltipTextLeft1:GetText())

        local currency = ItemUpgradeFrameMoneyFrame.Currency
        GameTooltip:Hide()
        currency:GetScript('OnEnter')(currency)
        assert(GameTooltip:IsShown())
        assert(GameTooltipTextLeft1:GetText() == C_CurrencyInfo.GetCurrencyInfo(396).name,
            GameTooltipTextLeft1:GetText())
    "#);
}
