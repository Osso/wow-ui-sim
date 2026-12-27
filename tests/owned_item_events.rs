//! Each change of the owned items sends the same events. See `docs/specs/owned-item-events.md`.

use crate::common::event_log;
use wow_ui_sim::client_profile::ACTIVE;
use wow_ui_sim::lua_api::WowLuaEnv;

const SLOT: &str = "ACTIONBAR_SLOT_CHANGED|1";
const BAG: &str = "BAG_UPDATE|0";
const DELAYED: &str = "BAG_UPDATE_DELAYED";
const BREAD_COUNT: &str = "ITEM_COUNT_CHANGED|4540";

/// Five pieces of bread in the first slot of the backpack and on the first action button. A merchant
/// buys bread on each client; Retail has no sell price for water (159).
fn env() -> WowLuaEnv {
    let env = WowLuaEnv::new().expect("create env");
    env.exec(
        r#"
        BREAD, STONE = 4540, 6948
        A_Admin.ClearBags()
        A_Admin.ClearActionBars()
        A_Admin.AddBagItem(0, 1, BREAD, 5)
        C_Container.PickupContainerItem(0, 1)
        PlaceAction(1)
        ClearCursor()
        A_Admin.SetMoney(1000000)
        "#,
    )
    .expect("prepare the bags");
    event_log::install(&env);
    env
}

/// The events of `script` that this contract owns.
#[track_caller]
fn events(env: &WowLuaEnv, script: &str) -> Vec<String> {
    event_log::take(env);
    if let Err(error) = env.exec(script) {
        panic!("{script}: {error}");
    }
    let mut events = event_log::take(env);
    events.retain(|event| {
        let name = event.split('|').next().unwrap_or_default();
        [
            "ACTIONBAR_SLOT_CHANGED",
            "BAG_UPDATE",
            DELAYED,
            "ITEM_COUNT_CHANGED",
        ]
        .contains(&name)
    });
    events
}

/// `events`, without `ITEM_COUNT_CHANGED` on a client that does not send it.
fn on_this_client(events: &[&str]) -> Vec<String> {
    let sent = events
        .iter()
        .filter(|event| ACTIVE.shares_retail_12_api() || !event.starts_with("ITEM_COUNT_CHANGED"));
    sent.map(|event| event.to_string()).collect()
}

#[test]
fn a_purchase_and_a_sale_send_the_events_of_a_stack() {
    let env = env();
    env.exec(
        "A_Admin.SetMerchantItems({BREAD}) A_Admin.SetMerchantOfferCost(1, 1) A_Admin.OpenMerchant()",
    )
    .unwrap();
    let expected = on_this_client(&[SLOT, BAG, DELAYED, BREAD_COUNT]);
    assert_eq!(events(&env, "BuyMerchantItem(1, 2)"), expected);
    assert_eq!(events(&env, "C_Container.UseContainerItem(0, 1)"), expected);
}

/// The paid items can be in another bag than the bought one.
#[test]
fn a_purchase_also_announces_the_items_that_it_costs() {
    let env = env();
    env.exec(
        "A_Admin.AddBagItem(1, 1, STONE, 1)
        A_Admin.SetMerchantItems({BREAD})
        A_Admin.SetMerchantOfferCost(1, 1, {{STONE, 1}})
        A_Admin.OpenMerchant()",
    )
    .unwrap();
    assert_eq!(
        events(&env, "BuyMerchantItem(1, 1)"),
        on_this_client(&[
            SLOT,
            BAG,
            "BAG_UPDATE|1",
            DELAYED,
            BREAD_COUNT,
            "ITEM_COUNT_CHANGED|6948"
        ])
    );
}

#[test]
fn a_move_changes_no_count_and_no_action_slot() {
    let env = env();
    let moved = "C_Container.PickupContainerItem(0, 1) C_Container.PickupContainerItem(0, 2)";
    assert_eq!(events(&env, moved), [BAG, DELAYED]);
}

#[test]
fn a_split_and_a_merge_change_the_stacks_but_not_the_count() {
    let env = env();
    let split = "C_Container.SplitContainerItem(0, 1, 2) C_Container.PickupContainerItem(0, 2)";
    assert_eq!(events(&env, split), [SLOT, BAG, DELAYED]);
    let merge = "C_Container.PickupContainerItem(0, 2) C_Container.PickupContainerItem(0, 1)";
    assert_eq!(events(&env, merge), [SLOT, BAG, DELAYED]);
}

#[test]
fn a_deleted_stack_sends_the_count() {
    let env = env();
    let delete = "C_Container.PickupContainerItem(0, 1) DeleteCursorItem()";
    let expected = on_this_client(&[SLOT, BAG, DELAYED, BREAD_COUNT]);
    assert_eq!(events(&env, delete), expected);
}

/// The offered item is still the property of the player until both sides accept.
#[test]
fn a_trade_sends_the_count_when_it_completes() {
    let env = env();
    env.exec(r#"InitiateTrade("Jaina")"#).unwrap();
    let offer = "C_Container.PickupContainerItem(0, 1) ClickTradeButton(1)";
    assert_eq!(events(&env, offer), [SLOT, BAG, DELAYED]);
    let accept = |trade: &mut wow_ui_sim::lua_api::state::TradeState| trade.target_accepted = true;
    env.state().borrow_mut().active_trade.as_mut().map(accept);
    let expected = on_this_client(&[BREAD_COUNT]);
    assert_eq!(events(&env, "AcceptTrade()"), expected);
}

#[test]
fn the_admin_functions_send_the_events_once() {
    let env = env();
    let expected = on_this_client(&[SLOT, BAG, DELAYED, BREAD_COUNT]);
    assert_eq!(events(&env, "A_Admin.AddBagItem(0, 2, BREAD, 1)"), expected);
    assert_eq!(events(&env, "A_Admin.SetReagentCount(BREAD, 9)"), expected);
    assert_eq!(events(&env, "A_Admin.RemoveBagItem(0, 1)"), expected);
    env.exec("A_Admin.AddBagItem(0, 1, BREAD, 1)").unwrap();
    assert_eq!(events(&env, "A_Admin.ClearBags()"), expected);
}

#[test]
fn a_worn_item_sends_its_count_without_a_bag_event() {
    let env = env();
    env.exec("A_Admin.UnequipItem(6)").unwrap();
    let expected = on_this_client(&["ITEM_COUNT_CHANGED|4328"]);
    assert_eq!(events(&env, "A_Admin.EquipItem(6, 4328)"), expected);
    assert_eq!(events(&env, "A_Admin.UnequipItem(6)"), expected);
}
