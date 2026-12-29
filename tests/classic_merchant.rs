//! Offers and purchases at the original MerchantFrame of Mists, Era and Anniversary.
#![cfg(any(
    feature = "client-mists",
    feature = "client-era",
    feature = "client-anniversary"
))]

use crate::classic_bags_bank::classic_env;
use crate::common::panel_fixtures::recorded_lua_errors;

const HEARTHSTONE: u32 = 6948;
const BREAD: u32 = 4540;
const LONGSWORD: u32 = 1728;

#[test]
fn the_title_is_the_name_of_the_merchant() {
    classic_env()
        .exec(
            r#"
        A_Admin.OpenMerchant(false, "Innkeeper Farley", 295)
        assert(UnitExists("npc") and UnitName("npc") == "Innkeeper Farley")
        assert(UnitGUID("npc"):find("-295-", 1, true))
        local title = MerchantNameText or MerchantFrame.TitleContainer.TitleText
        assert(title:GetText() == "Innkeeper Farley", title:GetText())
        "#,
        )
        .unwrap();
}

#[test]
fn a_money_offer_is_shown_and_bought_with_a_right_click() {
    let env = classic_env();
    env.exec(&format!(
        r#"
        A_Admin.SetMoney(1000)
        A_Admin.SetMerchantItems({{{HEARTHSTONE}}})
        A_Admin.SetMerchantOfferCost(1, 100)
        A_Admin.OpenMerchant()
        assert(MerchantFrame:IsShown(), 'the merchant opens')
        assert(select('#', GetMerchantItemInfo(1)) == 9)
        local name, _, price, stack, available, purchasable, usable, extended, currency =
            GetMerchantItemInfo(1)
        assert(name == 'Hearthstone' and price == 100 and stack == 1 and available == -1)
        assert(purchasable and usable and extended == false and currency == nil)
        assert(GetMerchantItemInfo(2) == nil and GetMerchantItemID(2) == nil)
        assert(GetMerchantItemID(1) == {HEARTHSTONE})
        assert(MerchantItem1Name:GetText() == 'Hearthstone')
        assert(not CanMerchantRepair() and not MerchantRepairAllButton:IsShown())

        local count = C_Item.GetItemCount({HEARTHSTONE})
        MerchantItem1ItemButton:Click('RightButton')
        assert(GetMoney() == 900, GetMoney())
        assert(C_Item.GetItemCount({HEARTHSTONE}) == count + 1)

        A_Admin.OpenMerchant(true)
        assert(CanMerchantRepair())
        "#
    ))
    .unwrap();
    assert_eq!(recorded_lua_errors(&env), Vec::<String>::new());
}

#[test]
fn a_left_click_holds_the_offer_and_a_bag_slot_buys_it() {
    let env = classic_env();
    env.exec(&format!(
        r#"
        A_Admin.ClearBags()
        A_Admin.SetMoney(1000)
        A_Admin.SetMerchantItems({{{HEARTHSTONE}}})
        A_Admin.SetMerchantOfferCost(1, 100)
        A_Admin.OpenMerchant()
        if not shownBag(0) then OpenBackpack() end

        MerchantItem1ItemButton:Click('LeftButton')
        local kind, index = GetCursorInfo()
        assert(kind == 'merchant' and index == 1, tostring(kind))
        assert(GetMoney() == 1000, 'a pickup is free')
        slotButton(0, 3):Click('LeftButton')
        assert(GetCursorInfo() == nil)
        assert(GetMoney() == 900, GetMoney())
        assert(C_Container.GetContainerItemID(0, 3) == {HEARTHSTONE})

        PickupMerchantItem(1)
        PickupMerchantItem(0)
        assert(GetCursorInfo() == nil, 'a drop on the window releases the offer')
        PickupMerchantItem(2)
        assert(GetCursorInfo() == nil, 'no offer in this row')
        PickupMerchantItem(1)
        CloseMerchant()
        C_Container.PickupContainerItem(0, 5)
        assert(GetCursorInfo() == nil and GetMoney() == 900, 'a closed merchant sells nothing')
        "#
    ))
    .unwrap();
    assert_eq!(recorded_lua_errors(&env), Vec::<String>::new());
}

#[test]
fn a_bag_button_takes_the_price_of_the_offer() {
    let env = classic_env();
    env.exec(&format!(
        r#"
        A_Admin.SetMerchantItems({{{HEARTHSTONE}}})
        A_Admin.SetMerchantOfferCost(1, 100)
        A_Admin.OpenMerchant()
        local function count() return C_Item.GetItemCount({HEARTHSTONE}) end
        local targets = {{
            backpack = function() PutItemInBackpack() end,
            bag = function() PutItemInBag(C_Container.ContainerIDToInventoryID(1)) end,
        }}
        for name, drop in pairs(targets) do
            for _, money in ipairs({{ 99, 100 }}) do
                A_Admin.SetMoney(money)
                local before = count()
                PickupMerchantItem(1)
                drop()
                local bought = money == 100 and 1 or 0
                assert(count() == before + bought, name .. ' count at ' .. money)
                assert(GetMoney() == money - 100 * bought, name .. ' money at ' .. money)
                assert(GetCursorInfo() == nil, name .. ' cursor')
            end
        end
        "#
    ))
    .unwrap();
}

#[test]
fn a_held_bag_item_is_sold_on_an_offer() {
    let env = classic_env();
    env.exec(&format!(
        r#"
        A_Admin.ClearBags()
        A_Admin.AddBagItem(0, 1, {BREAD}, 2)
        A_Admin.SetMoney(0)
        A_Admin.SetMerchantItems({{{HEARTHSTONE}}})
        A_Admin.OpenMerchant()
        C_Container.PickupContainerItem(0, 1)
        MerchantItem1ItemButton:Click('LeftButton')
        assert(GetCursorInfo() == nil and GetMoney() > 0, GetMoney())
        assert(C_Item.GetItemCount({BREAD}) == 0)
        assert(GetNumBuybackItems() == 1)
        "#
    ))
    .unwrap();
}

/// `MerchantFrame_ConfirmExtendedItemCost` buys at once when no cost item is above Uncommon.
#[test]
fn an_offer_with_an_item_cost_is_bought_once_after_the_confirmation() {
    let env = classic_env();
    env.exec(&format!(
        r#"
        A_Admin.ClearBags()
        A_Admin.AddBagItem(0, 1, {LONGSWORD}, 1)
        A_Admin.AddBagItem(0, 2, {LONGSWORD}, 1)
        A_Admin.SetMerchantItems({{{HEARTHSTONE}}})
        A_Admin.SetMerchantOfferCost(1, 0, {{{{{LONGSWORD}, 1}}}})
        A_Admin.OpenMerchant()
        if not shownBag(0) then OpenBackpack() end
        MerchantItem1ItemButton:Click('LeftButton')
        slotButton(0, 3):Click('LeftButton')
        assert(C_Item.GetItemCount({HEARTHSTONE}) == 0, 'not before the confirmation')
        assert(StaticPopup_FindVisible('CONFIRM_PURCHASE_TOKEN_ITEM')):GetButton1():Click()
        assert(C_Item.GetItemCount({HEARTHSTONE}) == 1)
        assert(C_Item.GetItemCount({LONGSWORD}) == 1)
        assert(GetCursorInfo() == nil, 'the purchase releases the offer')
        "#
    ))
    .unwrap();
    assert_eq!(recorded_lua_errors(&env), Vec::<String>::new());
}

const REPAIR_SCENARIO: &str = r#"
    A_Admin.ClearBags()
    A_Admin.AddBagItem(0, 1, SWORD, 1)
    A_Admin.EquipItem(16, SWORD)
    A_Admin.SetBagItemDurability(0, 1, 50, 100)
    A_Admin.SetEquippedItemDurability(16, 25, 100)
    A_Admin.SetMoney(1000000)
    function bagWear() return C_Container.GetContainerItemDurability(0, 1) end
    function handWear() return GetInventoryItemDurability(16) end
"#;

fn repair_env() -> wow_ui_sim::lua_api::WowLuaEnv {
    let env = classic_env();
    env.exec(&format!("SWORD = {LONGSWORD}")).unwrap();
    env.exec(REPAIR_SCENARIO).unwrap();
    env
}

#[test]
fn the_repair_all_button_pays_the_quoted_cost() {
    let env = repair_env();
    env.exec(
        r#"
        A_Admin.OpenMerchant()
        assert(GetRepairAllCost() == 0, 'this merchant repairs nothing')
        CloseMerchant()
        A_Admin.OpenMerchant(true)
        local cost, canRepair = GetRepairAllCost()
        assert(cost > 0 and canRepair, cost)
        assert(MerchantRepairAllButton:IsShown())
        MerchantRepairAllButton:Click()
        assert(GetMoney() == 1000000 - cost, GetMoney())
        assert(bagWear() == 100 and handWear() == 100)
        cost, canRepair = GetRepairAllCost()
        assert(cost == 0 and not canRepair)
        "#,
    )
    .unwrap();
    assert_eq!(recorded_lua_errors(&env), Vec::<String>::new());
}

/// Bag sword: 50 points, held sword: 75; 8 copper each at item level 29, times 2.5 for epic.
#[test]
fn the_repair_cost_comes_from_the_durability_tables() {
    let env = repair_env();
    set_sword(&env, |sword| sword.item_level = 29);
    env.exec("A_Admin.OpenMerchant(true); assert(GetRepairAllCost() == 2500, GetRepairAllCost())")
        .unwrap();
    set_sword(&env, |sword| sword.item_level = u16::MAX);
    let last_row = if cfg!(feature = "client-mists") {
        1939
    } else {
        139
    };
    let cost: i64 = env.eval("return (GetRepairAllCost())").unwrap();
    assert_eq!(cost, last_row * 125 * 5 / 2 + 1, "half a copper rounds up");
}

fn set_sword(
    env: &wow_ui_sim::lua_api::WowLuaEnv,
    change: impl FnOnce(&mut wow_ui_sim::items::ItemInfo),
) {
    let mut sword = wow_ui_sim::items::get_item(LONGSWORD).unwrap().clone();
    change(&mut sword);
    env.state()
        .borrow_mut()
        .item_overrides
        .insert(LONGSWORD, sword);
}

/// A player's published cost of an uncommon cloth helm with item level 429 and 70 lost points.
#[cfg(feature = "client-mists")]
#[test]
fn the_repair_cost_equals_the_published_measurements() {
    use wow_ui_sim::c_api::merchant_repair::RepairDiscount;
    let env = repair_env();
    set_sword(&env, |helm| {
        helm.item_level = 429;
        helm.quality = 2;
        helm.item_class = Some(4);
        helm.item_subclass = Some(1);
    });
    env.exec(
        r#"
        A_Admin.SetEquippedItemDurability(16, 100, 100)
        A_Admin.SetBagItemDurability(0, 1, 0, 70)
        A_Admin.OpenMerchant(true)
        assert(GetRepairAllCost() == 55510, GetRepairAllCost())
        "#,
    )
    .unwrap();
    env.state().borrow_mut().merchant_repair_discount = Some(RepairDiscount::FactionTier(7));
    env.exec("assert(GetRepairAllCost() == 44408, GetRepairAllCost())")
        .unwrap();
}

/// Three costs of 1 copper: 20 % off the sum gives 2, but off each item 1 + 1 + 1.
#[test]
fn repair_all_applies_the_discount_once_to_the_sum() {
    use wow_ui_sim::c_api::merchant_repair::RepairDiscount;
    let env = repair_env();
    set_sword(&env, |sword| {
        sword.item_level = 1;
        sword.quality = 1;
    });
    env.state().borrow_mut().merchant_repair_discount = Some(RepairDiscount::FactionTier(7));
    env.exec(
        r#"
        A_Admin.AddBagItem(0, 2, SWORD, 1)
        A_Admin.SetBagItemDurability(0, 1, 99, 100)
        A_Admin.SetBagItemDurability(0, 2, 99, 100)
        A_Admin.SetEquippedItemDurability(16, 99, 100)
        A_Admin.OpenMerchant(true)
        assert(GetRepairAllCost() == 2, GetRepairAllCost())
        "#,
    )
    .unwrap();
}

#[test]
fn a_repair_needs_the_full_price() {
    let env = repair_env();
    set_sword(&env, |sword| sword.item_level = 29);
    env.exec(
        r#"
        A_Admin.OpenMerchant(true)
        if not shownBag(0) then OpenBackpack() end
        local errors, text = 0
        local listener = CreateFrame('Frame')
        listener:RegisterEvent('UI_ERROR_MESSAGE')
        listener:SetScript('OnEvent', function(_, _, _, message) errors, text = errors + 1, message end)
        A_Admin.SetMoney(2499)
        RepairAllItems()
        assert(errors == 1 and text == ERR_NOT_ENOUGH_MONEY, text)
        assert(bagWear() == 50 and handWear() == 25 and GetMoney() == 2499)

        A_Admin.SetMoney(999)
        ShowRepairCursor()
        slotButton(0, 1):Click('LeftButton')
        assert(errors == 2 and bagWear() == 50 and GetMoney() == 999)

        A_Admin.SetMoney(2500)
        RepairAllItems()
        assert(errors == 2 and GetMoney() == 0 and bagWear() == 100 and handWear() == 100)
        "#,
    )
    .unwrap();
    assert_eq!(recorded_lua_errors(&env), Vec::<String>::new());
}

#[test]
fn the_repair_cursor_repairs_the_clicked_item_for_the_tooltip_cost() {
    let env = repair_env();
    env.exec(
        r#"
        A_Admin.OpenMerchant(true)
        if not shownBag(0) then OpenBackpack() end
        local total = GetRepairAllCost()
        MerchantRepairItemButton:Click()
        assert(InRepairMode())
        GameTooltip:SetOwner(UIParent, 'ANCHOR_NONE')
        local bagCost = select(2, GameTooltip:SetBagItem(0, 1))
        local hasItem, _, handCost = GameTooltip:SetInventoryItem('player', 16)
        assert(hasItem and bagCost > 0 and handCost > 0 and bagCost + handCost == total)

        slotButton(0, 1):Click('LeftButton')
        assert(bagWear() == 100 and handWear() == 25, 'only the bag item')
        assert(GetCursorInfo() == nil and InRepairMode())
        assert(GetMoney() == 1000000 - bagCost, GetMoney())
        PickupInventoryItem(16)
        assert(handWear() == 100 and GetCursorInfo() == nil)
        assert(GetMoney() == 1000000 - total, GetMoney())

        MerchantRepairItemButton:Click()
        assert(not InRepairMode())
        slotButton(0, 1):Click('LeftButton')
        assert(GetCursorInfo() == 'item', 'a normal click picks the item up')
        ClearCursor()
        "#,
    )
    .unwrap();
    assert_eq!(recorded_lua_errors(&env), Vec::<String>::new());
}

#[test]
fn an_unpaid_repair_shows_an_error_and_the_repair_cursor_ends_with_the_merchant() {
    let env = repair_env();
    env.exec(
        r#"
        A_Admin.SetMoney(0)
        A_Admin.OpenMerchant(true)
        MerchantRepairItemButton:Click()
        local code, text
        local listener = CreateFrame('Frame')
        listener:RegisterEvent('UI_ERROR_MESSAGE')
        listener:SetScript('OnEvent', function(_, _, ...) code, text = ... end)
        PickupInventoryItem(16)
        assert(handWear() == 25 and GetMoney() == 0)
        assert(code == LE_GAME_ERR_NOT_ENOUGH_MONEY and text == ERR_NOT_ENOUGH_MONEY)

        CloseMerchant()
        assert(not InRepairMode())
        PickupInventoryItem(16)
        assert(GetCursorInfo() == 'item')
        ClearCursor()
        "#,
    )
    .unwrap();
}

fn displayed_cursor(env: &wow_ui_sim::lua_api::WowLuaEnv) -> u8 {
    env.state().borrow().cursor_storage.presentation_display
}

fn hold_dress_up_key(env: &wow_ui_sim::lua_api::WowLuaEnv, held: bool) {
    env.state().borrow_mut().modifier_keys.control = held;
}

const HOVER_SWORD: &str = "slotButton(0, 1):GetScript('OnEnter')(slotButton(0, 1))";
const LEAVE_SWORD: &str = "slotButton(0, 1):GetScript('OnLeave')(slotButton(0, 1))";

/// `ContainerFrame_Shared.lua:1455` calls `ShowInspectCursor`, `OnLeave` calls `ResetCursor`.
#[test]
fn the_dress_up_key_over_a_bag_item_shows_the_inspect_cursor() {
    let env = repair_env();
    env.exec("if not shownBag(0) then OpenBackpack() end")
        .unwrap();
    env.exec(HOVER_SWORD).unwrap();
    assert_eq!(displayed_cursor(&env), 1, "no key: pointer");
    hold_dress_up_key(&env, true);
    env.exec(HOVER_SWORD).unwrap();
    assert_eq!(displayed_cursor(&env), 7, "inspect");
    env.exec(LEAVE_SWORD).unwrap();
    assert_eq!(displayed_cursor(&env), 1, "pointer after leave");
    assert_eq!(recorded_lua_errors(&env), Vec::<String>::new());
}

#[test]
fn the_inspect_cursor_returns_to_the_repair_cursor() {
    let env = repair_env();
    env.exec(
        r#"
        A_Admin.OpenMerchant(true)
        if not shownBag(0) then OpenBackpack() end
        MerchantRepairItemButton:Click()
        "#,
    )
    .unwrap();
    hold_dress_up_key(&env, true);
    env.exec(HOVER_SWORD).unwrap();
    assert_eq!(displayed_cursor(&env), 7, "inspect");
    env.exec(LEAVE_SWORD).unwrap();
    assert_eq!(displayed_cursor(&env), 17, "repair");
    env.exec("assert(InRepairMode())").unwrap();
    assert_eq!(recorded_lua_errors(&env), Vec::<String>::new());
}

/// `ContainerFrame_Shared.lua:1458` calls `C_Container.ShowContainerSellCursor`.
#[test]
fn a_bag_item_shows_the_sell_cursor_at_a_merchant() {
    let env = repair_env();
    env.exec("A_Admin.OpenMerchant(); if not shownBag(0) then OpenBackpack() end")
        .unwrap();
    env.exec(HOVER_SWORD).unwrap();
    assert_eq!(displayed_cursor(&env), 3, "sell");
    env.exec(LEAVE_SWORD).unwrap();
    assert_eq!(displayed_cursor(&env), 1, "pointer after leave");
    assert_eq!(recorded_lua_errors(&env), Vec::<String>::new());
}

/// `MerchantFrame_OnUpdate` selects the cursor for the offer under the pointer.
#[test]
fn an_offer_shows_whether_the_player_can_pay() {
    let env = classic_env();
    env.exec(&format!(
        r#"
        A_Admin.SetMerchantItems({{ {BREAD} }})
        A_Admin.SetMerchantOfferCost(1, 25)
        A_Admin.SetMoney(100)
        A_Admin.OpenMerchant()
        MerchantItem1ItemButton:GetScript('OnEnter')(MerchantItem1ItemButton)
        MerchantFrame_OnUpdate(MerchantFrame, 0)
        "#
    ))
    .unwrap();
    assert_eq!(displayed_cursor(&env), 3, "buy");
    env.exec("A_Admin.SetMoney(0); MerchantFrame_OnUpdate(MerchantFrame, 0)")
        .unwrap();
    assert_eq!(displayed_cursor(&env), 49, "unable to buy");
    assert_eq!(recorded_lua_errors(&env), Vec::<String>::new());
}

#[test]
fn the_buyback_tab_shows_its_cursor() {
    let env = classic_env();
    env.exec(&format!(
        r#"
        A_Admin.ClearBags()
        A_Admin.AddBagItem(0, 1, {BREAD}, 1)
        A_Admin.OpenMerchant()
        C_Container.UseContainerItem(0, 1)
        MerchantFrameTab2:Click()
        "#
    ))
    .unwrap();
    let hover = "MerchantItem1ItemButton:GetScript('OnEnter')(MerchantItem1ItemButton)";
    env.exec(hover).unwrap();
    assert_eq!(displayed_cursor(&env), 3, "buy");
    env.exec(&format!("A_Admin.SetMoney(0); {hover}")).unwrap();
    assert_eq!(displayed_cursor(&env), 49, "unable to buy");
    assert_eq!(recorded_lua_errors(&env), Vec::<String>::new());
}

/// Clean room answer 116. `CurrencyTypes.Flags_0` bit 8 is set for Justice Points (395) and
/// not for the Darkmoon Prize Ticket (515).
#[cfg(feature = "client-mists")]
mod currency_offers {
    use super::*;
    use wow_ui_sim::lua_api::WowLuaEnv;

    const JUSTICE: i32 = 395;
    const DARKMOON_TICKET: i32 = 515;

    fn set_balance(env: &WowLuaEnv, id: i32, stored: i32) {
        let mut sim = env.state().borrow_mut();
        sim.currency_info.get_mut(&id).unwrap().quantity = stored;
    }

    fn balance(env: &WowLuaEnv, id: i32) -> i32 {
        env.state().borrow().currency_info[&id].quantity
    }

    #[test]
    fn a_scaled_price_is_shown_in_units_and_compared_and_paid_in_hundredths() {
        let env = classic_env();
        set_balance(&env, JUSTICE, 25_099);
        env.exec(&format!(
            r#"
            A_Admin.SetMerchantItems({{{HEARTHSTONE}}})
            A_Admin.SetMerchantOfferCost(1, 0, nil, {{{{{JUSTICE}, 12500}}}})
            A_Admin.OpenMerchant()
            assert(select(8, GetMerchantItemInfo(1)) == true, 'extended cost')
            assert(select(2, GetMerchantItemCostItem(1, 1)) == 125)
            assert(MerchantItem1AltCurrencyFrameItem1:GetText() == '125')

            local count = C_Item.GetItemCount({HEARTHSTONE})
            MerchantItem1ItemButton:Click('RightButton')
            assert(C_Item.GetItemCount({HEARTHSTONE}) == count, 'not before the confirmation')
            assert(StaticPopup_FindVisible('CONFIRM_PURCHASE_TOKEN_ITEM')):GetButton1():Click()
            assert(C_Item.GetItemCount({HEARTHSTONE}) == count + 1)
            assert(C_CurrencyInfo.GetCurrencyInfo({JUSTICE}).quantity == 125)
            "#
        ))
        .unwrap();
        assert_eq!(balance(&env, JUSTICE), 12_599);
        assert_eq!(recorded_lua_errors(&env), Vec::<String>::new());
    }

    #[test]
    fn a_balance_below_the_stored_price_buys_nothing() {
        let env = WowLuaEnv::new().unwrap();
        env.exec(&format!(
            "A_Admin.SetMerchantItems({{{HEARTHSTONE}}})
            A_Admin.SetMerchantOfferCost(1, 0, nil, {{{{{JUSTICE}, 12500}}}})"
        ))
        .unwrap();
        for (stored, affordable, left) in [(12_499, false, 12_499), (12_500, true, 0)] {
            set_balance(&env, JUSTICE, stored);
            env.exec(&format!(
                "assert(CanAffordMerchantItem(1) == {affordable})
                BuyMerchantItem(1)"
            ))
            .unwrap();
            assert_eq!(balance(&env, JUSTICE), left);
        }
    }

    #[test]
    fn a_price_without_the_flag_is_shown_and_paid_as_stored() {
        let env = WowLuaEnv::new().unwrap();
        set_balance(&env, DARKMOON_TICKET, 250);
        env.exec(&format!(
            "A_Admin.SetMerchantItems({{{HEARTHSTONE}}})
            A_Admin.SetMerchantOfferCost(1, 0, nil, {{{{{DARKMOON_TICKET}, 200}}}})
            assert(select(2, GetMerchantItemCostItem(1, 1)) == 200)
            BuyMerchantItem(1)
            assert(C_CurrencyInfo.GetCurrencyInfo({DARKMOON_TICKET}).quantity == 50)"
        ))
        .unwrap();
        assert_eq!(balance(&env, DARKMOON_TICKET), 50);
    }
}
