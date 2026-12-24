//! Item tooltips of the original merchant and loot frames of Mists, Era and Anniversary.
#![cfg(any(
    feature = "client-mists",
    feature = "client-era",
    feature = "client-anniversary"
))]

use crate::classic_bags_bank::classic_env;
use crate::common::panel_fixtures::recorded_lua_errors;
use wow_ui_sim::lua_api::WowLuaEnv;

const HEARTHSTONE: u32 = 6948;
const BREAD: u32 = 4540;

/// `hover(widget)` runs the stock `OnEnter` and returns the title of the tooltip.
const HOVER: &str = r#"
    itemScripts = 0
    GameTooltip:HookScript('OnTooltipSetItem', function() itemScripts = itemScripts + 1 end)
    function hover(widget)
        GameTooltip:Hide()
        widget:GetScript('OnEnter')(widget)
        return GameTooltip:NumLines() > 0 and GameTooltipTextLeft1:GetText() or nil
    end
    -- The number of lines that a setter adds to an empty tooltip.
    function added(method, ...)
        GameTooltip:Hide()
        GameTooltip:SetOwner(UIParent, 'ANCHOR_NONE')
        GameTooltip[method](GameTooltip, ...)
        return GameTooltip:NumLines()
    end
"#;

fn env_with_hover() -> WowLuaEnv {
    let env = classic_env();
    env.exec(HOVER).unwrap();
    env
}

fn run(env: &WowLuaEnv, script: &str) {
    env.exec(script).unwrap();
    assert_eq!(recorded_lua_errors(env), Vec::<String>::new());
}

#[test]
fn a_merchant_offer_and_its_item_price_show_the_items() {
    let env = env_with_hover();
    run(
        &env,
        &format!(
            r#"
            A_Admin.SetMerchantItems({{{HEARTHSTONE}, {BREAD}}})
            A_Admin.SetMerchantOfferCost(1, 100)
            A_Admin.SetMerchantOfferCost(2, 0, {{{{{HEARTHSTONE}, 2}}}})
            A_Admin.OpenMerchant()
            assert(hover(MerchantItem1ItemButton) == 'Hearthstone')
            assert(select(2, GameTooltip:GetItem()):find('item:{HEARTHSTONE}'))
            assert(itemScripts == 1, itemScripts)
            assert(hover(MerchantItem2AltCurrencyFrameItem1) == 'Hearthstone')
            assert(itemScripts == 2, itemScripts)
            -- An empty row keeps the old content, and a numeric string is a row.
            assert(select('#', GameTooltip:SetMerchantItem('2')) == 0)
            GameTooltip:SetMerchantItem(9)
            assert(GameTooltipTextLeft1:GetText() == GetItemInfo({BREAD}))
            assert(added('SetMerchantItem', 0) == 0 and added('SetMerchantItem', 9) == 0)
            assert(added('SetMerchantCostItem', 2, 2) == 0)
            assert(added('SetMerchantCostItem', 9, 1) == 0)
            "#
        ),
    );
}

#[test]
fn a_sold_item_shows_at_both_buyback_buttons() {
    let env = env_with_hover();
    run(
        &env,
        &format!(
            r#"
            A_Admin.ClearBags()
            A_Admin.AddBagItem(0, 1, {BREAD}, 1)
            A_Admin.OpenMerchant()
            C_Container.UseContainerItem(0, 1)
            local name = GetItemInfo({BREAD})
            assert(hover(MerchantBuyBackItemItemButton) == name)
            MerchantFrameTab2:Click()
            assert(hover(MerchantItem1ItemButton) == name)
            assert(itemScripts == 2, itemScripts)
            assert(added('SetBuybackItem', 0) == 0 and added('SetBuybackItem', 2) == 0)
            "#
        ),
    );
}

#[test]
fn a_loot_slot_and_a_loot_roll_show_the_item() {
    let env = env_with_hover();
    run(
        &env,
        &format!(
            r#"
            A_Admin.ClearLoot()
            A_Admin.AddLootItem({HEARTHSTONE}, 1)
            FireEvent('LOOT_OPENED', false)
            assert(LootFrame:IsShown())
            assert(hover(LootButton1) == 'Hearthstone')

            local name = GetItemInfo({BREAD})
            A_Admin.StartLootRoll(7, 30, name, 'Interface\\Icons\\INV_Misc_Food_11', 1, 1,
                '|cffffffff|Hitem:{BREAD}::::::::|h[' .. name .. ']|h|r')
            assert(GroupLootFrame1:IsShown())
            assert(hover(GroupLootFrame1.IconFrame) == name)
            assert(itemScripts == 2, itemScripts)
            assert(added('SetLootItem', 2) == 0 and added('SetLootCurrency', 1) == 0)
            assert(added('SetLootRollItem', 8) == 0)
            "#
        ),
    );
}

#[test]
fn a_bag_item_and_a_worn_item_run_the_item_script_before_the_tooltip_shows() {
    const HELM: u32 = 12640;
    let env = env_with_hover();
    run(
        &env,
        &format!(
            r#"
            A_Admin.ClearBags()
            A_Admin.AddBagItem(0, 1, {BREAD}, 1)
            A_Admin.EquipItem(1, {HELM})
            local shown = {{}}
            GameTooltip:HookScript('OnTooltipSetItem', function(self)
                shown[#shown + 1] = self:IsShown()
            end)
            assert(added('SetBagItem', 0, 1) > 0 and GameTooltip:IsShown())
            assert(added('SetInventoryItem', 'player', 1) > 0 and GameTooltip:IsShown())
            assert(#shown == 2 and not shown[1] and not shown[2], #shown)
            "#
        ),
    );
}

#[cfg(feature = "client-mists")]
#[test]
fn a_currency_loot_slot_and_a_currency_price_show_the_currency() {
    use wow_ui_sim::lua_api::state::LootSlot;
    const JUSTICE: i32 = 395;

    let env = env_with_hover();
    {
        let mut sim = env.state().borrow_mut();
        sim.loot_slots.push(LootSlot::Currency {
            currency_id: JUSTICE,
            quantity: 5,
        });
        sim.loot_frame_open = true;
    }
    run(
        &env,
        &format!(
            r#"
            FireEvent('LOOT_OPENED', false)
            local currency = C_CurrencyInfo.GetCurrencyInfo({JUSTICE})
            local name = currency.name
            local texture, item, quantity, currencyID, quality = GetLootSlotInfo(1)
            assert(texture == currency.iconFileID and item == name and quantity == 5)
            assert(currencyID == {JUSTICE} and quality == currency.quality)
            -- The stock loot button shows the currency.
            assert(LootButton1Text:GetText() == name, tostring(LootButton1Text:GetText()))
            local reference = UIParent:CreateTexture()
            reference:SetTexture(currency.iconFileID)
            assert(LootButton1IconTexture:GetTexture() == reference:GetTexture())
            assert(LootButton1Count:IsShown() and LootButton1Count:GetText() == '5')
            assert(LootButton1.quality == currency.quality)
            assert(hover(LootButton1) == name)

            A_Admin.SetMerchantItems({{{HEARTHSTONE}}})
            A_Admin.SetMerchantOfferCost(1, 0, nil, {{{{{JUSTICE}, 12500}}}})
            A_Admin.OpenMerchant()
            assert(hover(MerchantItem1AltCurrencyFrameItem1) == name)
            assert(itemScripts == 0, itemScripts)

            -- The currencies of a cost come before its items.
            A_Admin.SetMerchantOfferCost(1, 0, {{{{{HEARTHSTONE}, 1}}}}, {{{{{JUSTICE}, 100}}}})
            A_Admin.OpenMerchant()
            MerchantFrame_Update()
            assert(hover(MerchantItem1AltCurrencyFrameItem1) == name)
            assert(hover(MerchantItem1AltCurrencyFrameItem2) == 'Hearthstone')
            "#
        ),
    );
}
