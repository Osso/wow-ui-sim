//! The black market events of clean room 359: Mists, Retail and Forever. PTR is INFERRED from Retail.

#![cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever",
    feature = "client-mists"
))]

use crate::common::event_log;
use wow_ui_sim::lua_api::WowLuaEnv;

const OPEN: [&str; 2] = [
    "BLACK_MARKET_OPEN",
    "PLAYER_INTERACTION_MANAGER_FRAME_SHOW|27",
];
const CLOSE: [&str; 3] = [
    "BLACK_MARKET_CLOSE",
    "PLAYER_INTERACTION_MANAGER_FRAME_HIDE|27",
    "PLAYER_INTERACTION_MANAGER_FRAME_HIDE|0",
];
const LIST: [&str; 1] = ["BLACK_MARKET_ITEM_UPDATE"];

fn env() -> WowLuaEnv {
    let env = WowLuaEnv::new().expect("env");
    env.exec("A_Admin.SetManualClock(100)").unwrap();
    event_log::install(&env);
    env
}

/// The market and interaction events that `script` sends.
fn events(env: &WowLuaEnv, script: &str) -> Vec<String> {
    event_log::take(env);
    env.exec(script).unwrap();
    let mut log = event_log::take(env);
    log.retain(|line| line.contains("BLACK_MARKET_") || line.contains("INTERACTION_MANAGER"));
    log
}

fn set_market(env: &WowLuaEnv, view_only: bool) -> Vec<String> {
    let snapshot = format!(r#"{{"items":[],"viewOnly":{view_only}}}"#);
    events(env, &format!("A_Admin.SetBlackMarketState([[{snapshot}]])"))
}

#[test]
fn the_open_sends_no_list_and_the_request_is_answered_later() {
    let env = env();
    assert_eq!(set_market(&env, false), OPEN);
    assert!(events(&env, "A_Admin.AdvanceTime(5)").is_empty());
    assert!(events(&env, "C_BlackMarket.RequestItems()").is_empty());
    assert_eq!(events(&env, "A_Admin.AdvanceTime(0.1)"), LIST);
}

#[test]
fn a_second_request_needs_more_than_one_second() {
    let env = env();
    set_market(&env, false);
    let twice =
        "C_BlackMarket.RequestItems(); C_BlackMarket.RequestItems(); A_Admin.AdvanceTime(1)";
    assert_eq!(events(&env, twice), LIST);
    let request = "C_BlackMarket.RequestItems(); A_Admin.AdvanceTime(0.25)";
    assert!(events(&env, request).is_empty(), "exactly one second");
    assert_eq!(events(&env, request), LIST);

    events(&env, "C_BlackMarket.Close()");
    set_market(&env, false);
    assert_eq!(events(&env, request), LIST, "the first after the open");
}

#[test]
fn the_close_sends_its_events_once_and_a_closed_market_sends_none() {
    let env = env();
    let close = "C_BlackMarket.Close()";
    assert!(events(&env, close).is_empty());
    assert!(events(&env, "C_BlackMarket.RequestItems(); A_Admin.AdvanceTime(2)").is_empty());
    set_market(&env, false);
    assert_eq!(events(&env, close), CLOSE);
    assert!(events(&env, close).is_empty());
}

/// The stock `OnHide` closes again while the manager hides the panel.
#[test]
fn the_market_is_open_for_the_close_handlers_and_a_nested_close_sends_nothing() {
    let env = env();
    set_market(&env, false);
    let nested = r#"
        MarketAtClose = {}
        local frame = CreateFrame('Frame')
        frame:RegisterEvent('BLACK_MARKET_CLOSE')
        frame:RegisterEvent('PLAYER_INTERACTION_MANAGER_FRAME_HIDE')
        frame:SetScript('OnEvent', function()
            table.insert(MarketAtClose, tostring((C_BlackMarket.GetNumItems())))
            C_BlackMarket.Close()
        end)
        C_BlackMarket.Close()
    "#;
    assert_eq!(events(&env, nested), CLOSE);
    let states: String = env.eval("return table.concat(MarketAtClose, ' ')").unwrap();
    assert_eq!(states, "0 0 nil");
}

#[test]
fn the_same_npc_sends_a_new_list_and_another_npc_opens_again() {
    let env = env();
    set_market(&env, false);
    assert_eq!(set_market(&env, false), LIST);
    let reopened: Vec<&str> = CLOSE.into_iter().chain(OPEN).collect();
    assert_eq!(set_market(&env, true), reopened);
}

/// The client has no list before the first answer, and keeps it during the next request (INFERRED).
#[test]
fn the_list_is_known_after_the_answer() {
    let env = env();
    let item = r#"{"marketID":7,"itemID":6948,"name":"Hearthstone","texture":"","quantity":1,"itemType":"","usable":true,
        "level":1,"levelType":"","sellerName":"","minBid":1,"minIncrement":1,"currBid":0,"youHaveHighBid":false,
        "numBids":0,"timeLeft":3,"link":"","quality":1}"#;
    env.exec(&format!(
        r#"
        function known()
            local byID, hot = C_BlackMarket.GetItemInfoByID(7), C_BlackMarket.GetHotItem()
            return C_BlackMarket.GetNumItems() == 1 and byID ~= nil and hot ~= nil
                and C_BlackMarket.GetItemInfoByIndex(1) ~= nil
        end
        A_Admin.SetBlackMarketState([[{{"items":[{item}],"hotItemMarketID":7,"viewOnly":false}}]])
        assert(C_BlackMarket.GetNumItems() == 0 and not C_BlackMarket.GetHotItem())
        assert(not C_BlackMarket.GetItemInfoByID(7) and not C_BlackMarket.GetItemInfoByIndex(1))
        C_BlackMarket.RequestItems()
        assert(not known(), "the request is not answered")
        A_Admin.AdvanceTime(2)
        assert(known(), "after the answer")
        C_BlackMarket.RequestItems()
        assert(known(), "during the next request")
        "#
    ))
    .unwrap();
}
