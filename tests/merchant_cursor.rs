//! `PickupMerchantItem` and the targets of a held offer (answer 130, R37).

use crate::common::event_log;
use wow_ui_sim::lua_api::WowLuaEnv;

fn env_with_merchant_items(items: &[u32]) -> WowLuaEnv {
    let env = WowLuaEnv::new().unwrap();
    env.state().borrow_mut().merchant_items = items.to_vec();
    env
}

#[cfg(any(feature = "client-ptr", feature = "client-retail"))]
#[test]
fn pickup_merchant_item_returns_the_selected_row() {
    let env = env_with_merchant_items(&[6948, 6256]);
    env.exec(
        r#"
        local cursorChanges = {}
        local gridShown = false
        local listener = CreateFrame('Frame')
        listener:RegisterEvent('CURSOR_CHANGED')
        listener:RegisterEvent('ACTIONBAR_SHOWGRID')
        listener:SetScript('OnEvent', function(_, event, ...)
            if event == 'ACTIONBAR_SHOWGRID' then
                gridShown = true
                return
            end
            local empty, mode, previous = ...
            cursorChanges[#cursorChanges + 1] = { empty, mode, previous }
        end)

        PickupMerchantItem(2)
        local kind, merchantIndex = GetCursorInfo()
        assert(select('#', GetCursorInfo()) == 2, 'GetCursorInfo must return exactly two values')
        assert(kind == 'merchant' and merchantIndex == 2, 'merchant tuple must contain the selected row')
        assert(not gridShown, 'merchant pickup must not show the action-bar grid')
        assert(#cursorChanges == 1, 'merchant pickup must emit one cursor change')
        assert(cursorChanges[1][1] == false, 'cursor change must report a nonempty cursor')
        assert(
            cursorChanges[1][2] == 5 and cursorChanges[1][3] == 0,
            'cursor change must report merchant mode and previous mode zero'
        )
        "#,
    )
    .unwrap();
    let cursor = env.state().borrow().cursor_item.clone();
    assert!(matches!(
        cursor,
        Some(wow_ui_sim::lua_api::state::CursorInfo::Item {
            item_id: 6256,
            origin: wow_ui_sim::lua_api::state::CursorItemOrigin::Merchant { index: 2 },
            ..
        })
    ));
}

#[cfg(any(feature = "client-ptr", feature = "client-retail"))]
#[test]
fn pickup_merchant_item_clears_for_invalid_inputs() {
    let env = env_with_merchant_items(&[6948, 6256]);
    env.exec(
        r#"
        local invalidCalls = {
            function() PickupMerchantItem() end,
            function() PickupMerchantItem(nil) end,
            function() PickupMerchantItem('1') end,
            function() PickupMerchantItem(0) end,
            function() PickupMerchantItem(3) end,
        }
        for index, pickup in ipairs(invalidCalls) do
            ClearCursor()
            C_Spell.PickupSpell(853)
            local ok, err = pcall(pickup)
            assert(ok, tostring(err))
            assert(select('#', GetCursorInfo()) == 0, 'invalid pickup ' .. index .. ' kept cursor')
        end
        "#,
    )
    .unwrap();
}

#[test]
fn pickup_merchant_item_truncates_fractional_index_and_errors_on_overflow() {
    let env = env_with_merchant_items(&[6948, 6256]);
    env.exec(
        r#"
        PickupMerchantItem(1.9)
        local kind, merchantIndex = GetCursorInfo()
        assert(select('#', GetCursorInfo()) == 2)
        assert(kind == 'merchant' and merchantIndex == 1)

        ClearCursor()
        local ok, err = pcall(PickupMerchantItem, 2147483648)
        assert(not ok and err == 'integer overflow attempting to store 2147483648.000000', tostring(err))
        ok, err = pcall(PickupMerchantItem, -2147483649)
        assert(not ok and err == 'integer overflow attempting to store -2147483649.000000', tostring(err))
        "#,
    )
    .unwrap();
}

#[cfg(feature = "client-ptr")]
#[test]
fn place_action_leaves_normal_merchant_cursor_and_slot_unchanged() {
    let env = env_with_merchant_items(&[6948]);
    {
        let mut sim = env.state().borrow_mut();
        sim.action_bars.remove(&202);
        sim.action_outfits.remove(&202);
        sim.action_macros.remove(&202);
    }
    env.exec(
        r#"
        local events = {}
        local listener = CreateFrame('Frame')
        for _, event in ipairs({
            'ACTIONBAR_HIDEGRID',
            'ACTIONBAR_SHOWGRID',
            'ACTIONBAR_SLOT_CHANGED',
            'ACTIONBAR_UPDATE_COOLDOWN',
            'CURSOR_CHANGED',
        }) do
            listener:RegisterEvent(event)
        end
        listener:SetScript('OnEvent', function(_, event)
            events[#events + 1] = event
        end)

        PickupMerchantItem(1)
        events = {}
        PlaceAction(202)
        local kind, merchantIndex = GetCursorInfo()
        assert(select('#', GetCursorInfo()) == 2)
        assert(kind == 'merchant' and merchantIndex == 1)
        assert(GetActionInfo(202) == nil)
        assert(#events == 0, table.concat(events, ','))
        "#,
    )
    .unwrap();
}

const HEARTHSTONE: u32 = 6948;
const BREAD: u32 = 4540;
#[cfg(not(feature = "client-wowforever"))]
const SWORD: u32 = 1728;
#[cfg(feature = "client-wowforever")]
const SWORD: u32 = 935;
const MAIN_HAND: i32 = 16;

/// An open merchant that sells each item for 100 copper, a purse of 1000 and empty bags.
fn open_merchant(items: &[u32]) -> WowLuaEnv {
    let env = env_with_merchant_items(items);
    env.state().borrow_mut().player.equipped_items.clear();
    env.exec(
        r#"
        A_Admin.ClearBags()
        A_Admin.SetMoney(1000)
        for index = 1, 3 do A_Admin.SetMerchantOfferCost(index, 100) end
        A_Admin.OpenMerchant(true)
        "#,
    )
    .unwrap();
    env
}

/// The places of an item in the bags, in order.
fn bag_places(env: &WowLuaEnv, item_id: u32) -> Vec<(i32, i32)> {
    let sim = env.state().borrow();
    let mut places: Vec<_> = sim
        .bag_items
        .iter()
        .filter(|(_, item)| item.item_id == item_id)
        .map(|(place, _)| *place)
        .collect();
    places.sort();
    places
}

fn worn(env: &WowLuaEnv, slot: i32) -> Option<u32> {
    let sim = env.state().borrow();
    sim.player
        .equipped_items
        .get(&slot)
        .map(|item| item.item_id)
}

fn money(env: &WowLuaEnv) -> i64 {
    env.state().borrow().player.money
}

#[test]
fn a_second_pickup_releases_the_same_item_and_replaces_another() {
    let env = open_merchant(&[HEARTHSTONE, SWORD, HEARTHSTONE]);
    env.exec(
        r#"
        local function held() return (select(2, GetCursorInfo())) end
        for _, second in ipairs({1, 3}) do
            PickupMerchantItem(1)
            assert(held() == 1)
            PickupMerchantItem(second)
            assert(GetCursorInfo() == nil, 'the same item at index ' .. second)
        end
        PickupMerchantItem(1)
        PickupMerchantItem(2)
        assert(held() == 2, 'another item replaces the offer')
        PickupMerchantItem(4)
        assert(GetCursorInfo() == nil, 'no offer')
        "#,
    )
    .unwrap();
}

#[test]
fn a_held_offer_is_not_an_own_item() {
    let env = open_merchant(&[SWORD]);
    env.exec(&format!(
        r#"
        PickupMerchantItem(1)
        assert(select('#', GetCursorInfo()) == 2)
        assert(select('#', C_Cursor.GetCursorItem()) == 0)
        assert(not CursorHasItem())
        EquipCursorItem({MAIN_HAND})
        assert(GetCursorInfo() == 'merchant', 'an equip request needs an own item')
        "#
    ))
    .unwrap();
    assert_eq!((worn(&env, MAIN_HAND), money(&env)), (None, 1000));
}

#[test]
fn a_bag_target_names_the_bag_of_the_purchase() {
    let env = open_merchant(&[HEARTHSTONE]);
    let bag_slot = env.state().borrow().bag_info[&2].inventory_slot.unwrap();
    let mut expected = Vec::new();
    for (drop, place) in [
        (format!("PutItemInBag({bag_slot})"), (2, 1)),
        ("PutItemInBackpack()".to_owned(), (0, 1)),
    ] {
        env.exec(&format!("PickupMerchantItem(1); {drop}")).unwrap();
        env.exec("assert(GetCursorInfo() == nil)").unwrap();
        expected.push(place);
        expected.sort();
        assert_eq!(bag_places(&env, HEARTHSTONE), expected, "{drop}");
    }
    assert_eq!(money(&env), 800);
}

/// A moved item may go into each bag that the player chooses, and so may a purchase.
#[test]
fn a_purchase_dropped_on_a_profession_bag_goes_into_it() {
    const HERB_BAG_FAMILY: i32 = 0x20;
    let env = open_merchant(&[HEARTHSTONE]);
    let bag_slot = {
        let mut sim = env.state().borrow_mut();
        let bag = sim.bag_info.get_mut(&2).unwrap();
        bag.family = HERB_BAG_FAMILY;
        bag.inventory_slot.unwrap()
    };
    env.exec(&format!("PickupMerchantItem(1); PutItemInBag({bag_slot})"))
        .unwrap();
    assert_eq!(bag_places(&env, HEARTHSTONE), [(2, 1)]);
    assert_eq!(money(&env), 900);
}

/// INFERRED: a purchase needs an empty slot that fits the item.
#[test]
fn an_equipment_slot_wears_the_purchase() {
    let env = open_merchant(&[SWORD]);
    env.exec(&format!(
        r#"
        changes = {{}}
        local listener = CreateFrame('Frame')
        listener:RegisterEvent('PLAYER_EQUIPMENT_CHANGED')
        listener:SetScript('OnEvent', function(_, _, slot) table.insert(changes, slot) end)
        for _, slot in ipairs({{ 1, {MAIN_HAND}, {MAIN_HAND} }}) do
            PickupMerchantItem(1)
            PickupInventoryItem(slot)
            assert(GetCursorInfo() == nil, 'slot ' .. slot)
        end
        assert(#changes == 1 and changes[1] == {MAIN_HAND}, table.concat(changes, ','))
        "#
    ))
    .unwrap();
    assert_eq!((worn(&env, 1), worn(&env, MAIN_HAND)), (None, Some(SWORD)));
    assert_eq!(money(&env), 900, "one purchase");
    assert!(bag_places(&env, SWORD).is_empty());
}

#[test]
fn an_own_item_is_sold_before_the_index_is_read() {
    let env = open_merchant(&[HEARTHSTONE]);
    env.exec(&format!(
        r#"
        A_Admin.AddBagItem(0, 1, {BREAD}, 2)
        A_Admin.EquipItem({MAIN_HAND}, {SWORD})
        local before = GetMoney()
        for count, pickup in ipairs({{
            function() (C_Container and C_Container.PickupContainerItem or PickupContainerItem)(0, 1) end,
            function() PickupInventoryItem({MAIN_HAND}) end,
        }}) do
            pickup()
            assert(CursorHasItem())
            PickupMerchantItem(0)
            assert(GetCursorInfo() == nil and GetNumBuybackItems() == count)
            assert(GetMoney() > before)
            before = GetMoney()
        end
        "#
    ))
    .unwrap();
    assert_eq!(worn(&env, MAIN_HAND), None);
}

/// VERIFIED (answer 260, Retail and Mists): the client clears the cursor also for an item without
/// a price. The refusal without an error is simulator policy.
#[test]
fn an_item_without_a_price_leaves_the_cursor_and_stays_in_its_bag() {
    let env = open_merchant(&[BREAD]);
    let price = env
        .state()
        .borrow()
        .item_info(HEARTHSTONE)
        .unwrap()
        .sell_price;
    assert_eq!(price, 0, "the fixture has no price");
    env.exec(&format!(
        r#"
        A_Admin.AddBagItem(0, 1, {HEARTHSTONE}, 1)
        for _, sell in ipairs({{function() PickupMerchantItem(0) end, SellCursorItem}}) do
            C_Container.PickupContainerItem(0, 1)
            assert(CursorHasItem())
            sell()
            assert(GetCursorInfo() == nil, 'the cursor is clear')
            local info = C_Container.GetContainerItemInfo(0, 1)
            assert(info.itemID == {HEARTHSTONE} and not info.isLocked)
            assert(GetNumBuybackItems() == 0 and GetMoney() == 1000)
        end
        "#
    ))
    .unwrap();
}

/// VERIFIED (answer 260, Retail and Mists): only `PickupMerchantItem` asks.
#[cfg(not(feature = "client-wrath"))]
#[test]
fn a_bound_item_with_trade_time_left_asks_before_the_sale() {
    use wow_ui_sim::c_api::item_spell::item_equip::OwnedItemEquipInputs;
    let env = open_merchant(&[HEARTHSTONE]);
    env.exec(&format!("A_Admin.AddBagItem(0, 1, {SWORD}, 1)"))
        .unwrap();
    {
        let mut sim = env.state().borrow_mut();
        sim.bag_items.get_mut(&(0, 1)).unwrap().owned_identity = Some(91);
        let inputs = OwnedItemEquipInputs {
            bound_marker: 1,
            trade_flags: 256,
            trade_timer_delta: Some(0),
            ..Default::default()
        };
        sim.item_equip.inputs.insert(91, inputs);
    }
    env.exec("C_Container.PickupContainerItem(0, 1)").unwrap();
    event_log::install(&env);
    env.exec("PickupMerchantItem(0)").unwrap();
    let events = event_log::take(&env);
    assert_eq!(events.len(), 1, "{events:?}");
    let question = "MERCHANT_CONFIRM_TRADE_TIMER_REMOVAL|";
    assert!(events[0].starts_with(question), "{events:?}");
    assert!(events[0].contains(&format!("item:{SWORD}")), "{events:?}");
    env.exec("assert(CursorHasItem() and GetMoney() == 1000)")
        .unwrap();
    env.exec("SellCursorItem(); assert(not CursorHasItem() and GetNumBuybackItems() == 1)")
        .unwrap();
    assert!(money(&env) > 1000 && bag_places(&env, SWORD).is_empty());
}

#[test]
fn a_part_of_a_stack_is_not_sold() {
    let env = open_merchant(&[HEARTHSTONE]);
    env.exec(&format!(
        r#"
        A_Admin.AddBagItem(0, 1, {BREAD}, 5)
        local split = C_Container and C_Container.SplitContainerItem or SplitContainerItem
        split(0, 1, 2)
        assert(CursorHasItem())
        PickupMerchantItem(1)
        assert(CursorHasItem(), 'the part stays on the cursor')
        assert(GetNumBuybackItems() == 0 and GetMoney() == 1000)
        "#
    ))
    .unwrap();
}

#[test]
fn the_repair_mode_ends_after_the_close_event() {
    let env = open_merchant(&[HEARTHSTONE]);
    env.exec(
        r#"
        local seen = {}
        local listener = CreateFrame('Frame')
        listener:RegisterEvent('MERCHANT_CLOSED')
        listener:SetScript('OnEvent', function() table.insert(seen, InRepairMode() and true or false) end)
        ShowRepairCursor()
        CloseMerchant()
        assert(#seen == 1 and seen[1] == true, 'repair mode is on during the event')
        assert(not InRepairMode())
        "#,
    )
    .unwrap();
}

#[test]
fn a_purchase_without_an_empty_slot_fills_a_stack_with_an_identity() {
    let env = open_merchant(&[BREAD]);
    env.exec(&format!(
        r#"
        for bag = 0, 4 do
            for slot = 1, C_Container.GetContainerNumSlots(bag) do
                A_Admin.AddBagItem(bag, slot, {HEARTHSTONE}, 1)
            end
        end
        A_Admin.AddBagItem(0, 2, {BREAD}, 5)
        "#
    ))
    .unwrap();
    {
        let mut sim = env.state().borrow_mut();
        sim.bag_items.get_mut(&(0, 2)).unwrap().owned_identity = Some(91);
    }
    env.exec("BuyMerchantItem(1)").unwrap();
    assert_eq!(bag_places(&env, BREAD), [(0, 2)]);
    let sim = env.state().borrow();
    let stack = &sim.bag_items[&(0, 2)];
    assert_eq!((stack.stack_count, stack.owned_identity), (6, Some(91)));
    assert_eq!(sim.player.money, 900);
}
