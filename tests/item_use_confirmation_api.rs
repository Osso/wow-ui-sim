//! C_Item pending-use confirmations on Retail and Forever (WM44-C/D).
#![cfg(any(feature = "client-retail", feature = "client-wowforever"))]

use crate::common::item_use::take_used;
use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::lua_api::state::BagItem;

fn owned(item_id: u32, identity: u64) -> BagItem {
    BagItem {
        owned_identity: Some(identity),
        item_id,
        stack_count: 1,
        hyperlink: None,
        durability: None,
        applied_transmog: None,
    }
}

fn pending_env() -> WowLuaEnv {
    let env = WowLuaEnv::new().unwrap();
    {
        let mut sim = env.state().borrow_mut();
        sim.bag_items.clear();
        sim.bag_items.insert((0, 2), owned(6948, 61));
        sim.bag_items.insert((0, 4), owned(7005, 62));
    }
    env
}

type Used = Option<(Option<i32>, i32)>;

/// The used item and the pending item after the call.
fn confirm(env: &WowLuaEnv, pending: u64, call: &str) -> (Used, Option<u64>) {
    env.state().borrow_mut().pending_item_use = Some(pending);
    env.exec(call).unwrap();
    let pending = env.state().borrow().pending_item_use;
    (take_used(env), pending)
}

const USED: Used = Some((Some(0), 2));

#[test]
fn confirmations_use_and_clear_the_pending_item() {
    let env = pending_env();
    assert_eq!(confirm(&env, 61, "C_Item.ConfirmOnUse()"), (USED, None));
    // An item without a use spell and an unresolved identity still clear it.
    assert_eq!(
        confirm(&env, 62, "C_Item.ConfirmNoRefundOnUse()"),
        (None, None)
    );
    assert_eq!(confirm(&env, 99, "C_Item.ConfirmBindOnUse()"), (None, None));
}

#[test]
fn end_bound_tradeable_consumes_only_for_item_consume() {
    let env = pending_env();
    for branch in ["gem", "itemenchant", "spellenchant"] {
        let call = format!("C_Item.EndBoundTradeable('{branch}')");
        assert_eq!(confirm(&env, 61, &call), (None, Some(61)), "{branch}");
    }
    let call = "C_Item.EndBoundTradeable('itemconsume')";
    assert_eq!(confirm(&env, 61, call), (USED, None));
}
