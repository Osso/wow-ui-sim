//! Which bags are carried. Container 5 is the reagent bag of Retail, PTR and
//! Forever, and the first bank bag of Mists, Wrath, Era and Anniversary.

use wow_ui_sim::lua_api::WowLuaEnv;

const HAS_REAGENT_BAG: bool = cfg!(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
));
const MONEY: i64 = 1_000_000;
/// A weapon of the client's item table. The Forever table has no row for 1728.
const WEAPON: u32 = if cfg!(feature = "client-wowforever") {
    2848
} else {
    1728
};
const BREAD: u32 = 4540;
const HEARTHSTONE: u32 = 6948;

fn sell_price(env: &WowLuaEnv, item_id: u32) -> Option<u32> {
    let state = env.state().borrow();
    state.item_info(item_id).map(|item| item.sell_price)
}

/// An item without its table values is neither repaired, sold nor counted on any
/// client, so the classic assertions would pass without proof.
fn assert_table_values(env: &WowLuaEnv) {
    for item_id in [WEAPON, BREAD] {
        let price = sell_price(env, item_id);
        assert!(price > Some(0), "item {item_id}: sell price {price:?}");
    }
    assert!(sell_price(env, HEARTHSTONE).is_some(), "{HEARTHSTONE}");
    env.exec(&format!(
        "A_Admin.ClearBags()
        A_Admin.AddBagItem(0, 1, {WEAPON}, 1)
        A_Admin.SetBagItemDurability(0, 1, 50, 100)
        A_Admin.OpenMerchant(true)
        assert(GetRepairAllCost() > 0, 'item {WEAPON}: no repair cost')"
    ))
    .unwrap();
}

/// A damaged weapon and five bread in container 5, at a repair merchant that
/// sells a Hearthstone for two bread.
fn env_with_items_in_container_5() -> WowLuaEnv {
    let env = WowLuaEnv::new().unwrap();
    assert_table_values(&env);
    env.exec(&format!(
        "A_Admin.ClearBags()
        A_Admin.AddBagItem(5, 1, {WEAPON}, 1)
        A_Admin.SetBagItemDurability(5, 1, 50, 100)
        A_Admin.AddBagItem(5, 2, {BREAD}, 5)
        A_Admin.SetMoney({MONEY})
        A_Admin.SetMerchantItems({{{HEARTHSTONE}}})
        A_Admin.SetMerchantOfferCost(1, 0, {{{{{BREAD}, 2}}}})
        A_Admin.OpenMerchant(true)"
    ))
    .unwrap();
    env
}

fn money(env: &WowLuaEnv) -> i64 {
    env.state().borrow().player.money
}

fn weapon_durability(env: &WowLuaEnv) -> Option<(u32, u32)> {
    env.state().borrow().bag_items[&(5, 1)].durability
}

fn item_count(env: &WowLuaEnv, item_id: u32) -> i64 {
    env.eval(&format!("return C_Item.GetItemCount({item_id})"))
        .unwrap()
}

#[test]
fn repair_all_covers_only_carried_bags() {
    let env = env_with_items_in_container_5();
    let cost: i64 = env.eval("return (GetRepairAllCost())").unwrap();
    assert_eq!(cost > 0, HAS_REAGENT_BAG, "{cost}");
    env.exec("RepairAllItems()").unwrap();
    assert_eq!(money(&env), MONEY - cost);
    let current = if HAS_REAGENT_BAG { 100 } else { 50 };
    assert_eq!(weapon_durability(&env), Some((current, 100)));
}

#[test]
fn the_repair_cursor_charges_only_for_a_carried_item() {
    let env = env_with_items_in_container_5();
    env.exec("ShowRepairCursor(); C_Container.PickupContainerItem(5, 1)")
        .unwrap();
    assert_eq!(money(&env) < MONEY, HAS_REAGENT_BAG);
    let current = if HAS_REAGENT_BAG { 100 } else { 50 };
    assert_eq!(weapon_durability(&env), Some((current, 100)));
}

#[test]
fn using_an_item_sells_it_only_from_a_carried_bag() {
    let env = env_with_items_in_container_5();
    env.exec("C_Container.UseContainerItem(5, 2)").unwrap();
    assert_eq!(money(&env) > MONEY, HAS_REAGENT_BAG);
    let kept = env.state().borrow().bag_items.contains_key(&(5, 2));
    assert_eq!(kept, !HAS_REAGENT_BAG);
}

#[test]
fn a_held_item_is_sold_only_from_a_carried_bag() {
    let env = env_with_items_in_container_5();
    env.exec("C_Container.PickupContainerItem(5, 1); PickupMerchantItem(0); ClearCursor()")
        .unwrap();
    assert_eq!(money(&env) > MONEY, HAS_REAGENT_BAG);
    let kept = env.state().borrow().bag_items.contains_key(&(5, 1));
    assert_eq!(kept, !HAS_REAGENT_BAG);
}

#[test]
fn only_a_carried_stack_is_counted_and_pays_an_offer() {
    let env = env_with_items_in_container_5();
    let carried_bread = if HAS_REAGENT_BAG { 5 } else { 0 };
    assert_eq!(item_count(&env, BREAD), carried_bread);
    env.exec(&format!(
        "assert(CanAffordMerchantItem(1) == {HAS_REAGENT_BAG})
        BuyMerchantItem(1)"
    ))
    .unwrap();
    assert_eq!(item_count(&env, HEARTHSTONE), i64::from(HAS_REAGENT_BAG));
    let left = if HAS_REAGENT_BAG { 3 } else { 5 };
    assert_eq!(env.state().borrow().bag_items[&(5, 2)].stack_count, left);
}

/// Vendor Lua is the only source of these constants. The mainline `Constants.lua`
/// defines both; the classic files define only `NUM_BAG_SLOTS`.
#[test]
fn only_the_client_ui_defines_the_bag_slot_constants() {
    crate::common::with_timeout(120, || {
        let env = WowLuaEnv::new().unwrap();
        env.exec("assert(NUM_BAG_SLOTS == nil and NUM_TOTAL_EQUIPPED_BAG_SLOTS == nil)")
            .unwrap();
        crate::common::load_game_startup_inventory(&env);
        let total = if HAS_REAGENT_BAG { "5" } else { "nil" };
        env.exec(&format!(
            "assert(NUM_BAG_SLOTS == 4, NUM_BAG_SLOTS)
            assert(NUM_TOTAL_EQUIPPED_BAG_SLOTS == {total}, NUM_TOTAL_EQUIPPED_BAG_SLOTS)"
        ))
        .unwrap();
    });
}
