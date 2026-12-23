//! Each trade and close event reaches a handler once: at the call or from the queue, not both.

use super::{event_log, open_env, run};
use wow_ui_sim::lua_api::WowLuaEnv;

fn logged_env() -> WowLuaEnv {
    let env = open_env();
    event_log::install(&env);
    env
}

/// Deliveries of `event` by `step`, with two timer passes after it.
fn deliveries(env: &WowLuaEnv, step: &str, event: &str) -> usize {
    event_log::take(env);
    run(env, step);
    env.process_timers().expect("first timer pass");
    event_log::count_after_pass(env, event)
}

#[test]
fn trade_events_come_once() {
    let env = logged_env();
    let start = r#"InitiateTrade("Jaina")"#;
    assert_eq!(deliveries(&env, start, "TRADE_SHOW"), 1);
    assert_eq!(deliveries(&env, "CancelTrade()", "TRADE_CLOSED"), 1);

    assert_eq!(deliveries(&env, start, "TRADE_SHOW"), 1);
    let accept = "AcceptTrade()";
    assert_eq!(deliveries(&env, accept, "TRADE_ACCEPT_UPDATE"), 1);
    let settle = "A_Admin.AcceptTradeAsTarget()";
    assert_eq!(deliveries(&env, settle, "TRADE_CLOSED"), 1);
}

#[test]
fn close_events_come_once() {
    let env = logged_env();
    let merchant = r#"
        A_Admin.SetMerchantItems({ 159 })
        A_Admin.OpenMerchant(false)
        HideUIPanel(MerchantFrame)
        assert(not MerchantFrame:IsVisible())
    "#;
    assert_eq!(deliveries(&env, merchant, "MERCHANT_CLOSED"), 1);

    let loot = r#"
        A_Admin.ClearBags()
        A_Admin.ClearLoot()
        A_Admin.AddLootItem(159, 1)
        A_Admin.OpenLoot(false)
        LootButton1:Click()
        assert(not LootFrame:IsVisible())
    "#;
    assert_eq!(deliveries(&env, loot, "LOOT_CLOSED"), 1);
}

#[test]
fn roster_events_come_once_for_each_group_change() {
    let env = logged_env();
    run(&env, "A_Admin.SetPartySize(0)");
    let group = "A_Admin.SetPartySize(3)";
    assert_eq!(deliveries(&env, group, "PARTY_MEMBERS_CHANGED"), 1);
    let raid = "ConvertToRaid()";
    assert_eq!(deliveries(&env, raid, "RAID_ROSTER_UPDATE"), 1);
}
