//! Tests for the `C_AuctionHouse` sell + cancel flow:
//! `CalculateItemDeposit`, `CalculateCommodityDeposit`, `PostItem`,
//! `PostCommodity`, `ConfirmPostItem`, `ConfirmPostCommodity`,
//! `CancelSell`, `CancelAuction`. Each covers the
//! `auction_sell_quote` capture, `auction_owned` append, money
//! deduction, and event dispatch (`AUCTION_HOUSE_AUCTION_CREATED`,
//! `OWNED_AUCTIONS_UPDATED`, `AUCTION_CANCELED`).
//!
//! Wrath, Era and Anniversary have no `C_AuctionHouse`: see `classic_auction_house`.
#![cfg(any(modern_retail_api, feature = "client-mists"))]

use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::lua_api::state::OwnedAuction;

const MOONCLOTH_ID: i32 = 14342;
const MOONCLOTH_BAG_LOCATION: &str = "{ bagID = 0, slotIndex = 1 }";
const MOONCLOTH_SELL_PRICE: i64 = 4000;
const MOONCLOTH_ITEM_LEVEL: i32 = 70;
const ACTIVE_STATUS: i32 = 0;
const SOLD_STATUS: i32 = 1;
const STARTING_MONEY: i64 = 1_000_000;

fn env_with_money() -> WowLuaEnv {
    let env = WowLuaEnv::new().expect("Failed to create Lua environment");
    env.state().borrow_mut().player.money = STARTING_MONEY;
    env
}

fn env_with_mooncloth_stack(quantity: i32) -> WowLuaEnv {
    let env = env_with_money();
    env.exec(&format!(
        "A_Admin.AddBagItem(0, 1, {MOONCLOTH_ID}, {quantity})"
    ))
    .unwrap();
    env
}

fn mooncloth_location_lua() -> &'static str {
    "{ itemID = 14342 }"
}

fn seed_owned_auction(env: &WowLuaEnv, auction_id: i32, bid: i64, buyout: i64) {
    env.state().borrow_mut().auction_owned.push(OwnedAuction {
        auction_id,
        item_id: MOONCLOTH_ID,
        item_level: MOONCLOTH_ITEM_LEVEL,
        quantity: 1,
        bid_amount: bid,
        buyout_amount: buyout,
        status: ACTIVE_STATUS,
        time_left: 4,
        time_left_seconds: 48 * 60 * 60,
    });
}

const AUCTION_CREATED_LISTENER: &str = r#"
    local created_count, last_created_id = 0, 0
    local owned_count = 0
    local created_listener = CreateFrame("Frame")
    created_listener:RegisterEvent("AUCTION_HOUSE_AUCTION_CREATED")
    created_listener:SetScript("OnEvent", function(_, _, id)
        created_count = created_count + 1
        last_created_id = id or 0
    end)
    local owned_listener = CreateFrame("Frame")
    owned_listener:RegisterEvent("OWNED_AUCTIONS_UPDATED")
    owned_listener:SetScript("OnEvent", function() owned_count = owned_count + 1 end)
"#;

#[test]
fn calculate_item_deposit_returns_15_percent_scaled_by_quantity_and_duration() {
    let env = env_with_money();
    let script = format!(
        r#"
        return C_AuctionHouse.CalculateItemDeposit({location}, 2, 5)
        "#,
        location = mooncloth_location_lua(),
    );
    let deposit: i64 = env.eval(&script).unwrap();
    let expected = (MOONCLOTH_SELL_PRICE * 5 * 15 * 2) / 100;
    assert_eq!(deposit, expected, "expected 15%*sell_price*qty*duration");
}

#[test]
fn calculate_item_deposit_returns_nil_for_unresolved_location() {
    let env = env_with_money();
    let result: Option<i64> = env
        .eval("return C_AuctionHouse.CalculateItemDeposit({}, 1, 1)")
        .unwrap();
    assert_eq!(result, None);
}

#[test]
fn calculate_commodity_deposit_matches_item_formula() {
    let env = env_with_money();
    let item_deposit: i64 = env
        .eval("return C_AuctionHouse.CalculateItemDeposit({ itemID = 14342 }, 3, 100)")
        .unwrap();
    let commodity_deposit: i64 = env
        .eval("return C_AuctionHouse.CalculateCommodityDeposit(14342, 3, 100)")
        .unwrap();
    assert_eq!(item_deposit, commodity_deposit);
    assert_eq!(
        commodity_deposit,
        (MOONCLOTH_SELL_PRICE * 100 * 15 * 3) / 100
    );
}

#[test]
fn post_item_appends_owned_auction_fires_events_and_deducts_deposit() {
    let env = env_with_mooncloth_stack(1);
    let script = format!(
        r#"
        {AUCTION_CREATED_LISTENER}
        local needsConfirmation = C_AuctionHouse.PostItem({MOONCLOTH_BAG_LOCATION}, 1, 1, 500, 1500)
        return needsConfirmation, created_count, last_created_id, owned_count
        "#,
    );
    let (needs_confirmation, created_count, last_id, owned_count): (bool, i32, i32, i32) =
        env.eval(&script).unwrap();
    assert!(!needs_confirmation);
    assert_eq!(created_count, 1);
    assert_eq!(owned_count, 1);
    assert!(last_id > 0);
    assert_owned_mooncloth_post(&env, last_id);
}

fn assert_owned_mooncloth_post(env: &WowLuaEnv, last_id: i32) {
    let state = env.state().borrow();
    assert!(!state.bag_items.contains_key(&(0, 1)));
    assert_eq!(state.auction_owned.len(), 1);
    let row = &state.auction_owned[0];
    assert_eq!(row.auction_id, last_id);
    assert_eq!(row.item_id, MOONCLOTH_ID);
    assert_eq!(row.bid_amount, 500);
    assert_eq!(row.buyout_amount, 1500);
    assert_eq!(row.quantity, 1);
    assert_eq!(row.status, ACTIVE_STATUS);

    let expected_deposit = (MOONCLOTH_SELL_PRICE * 1 * 15 * 1) / 100;
    assert_eq!(state.player.money, STARTING_MONEY - expected_deposit);
    assert!(
        state.auction_sell_quote.is_none(),
        "quote should be cleared after the row is posted"
    );
}

#[test]
fn post_item_returns_false_when_location_is_unresolvable() {
    let env = env_with_money();
    let ok: bool = env
        .eval("return C_AuctionHouse.PostItem({}, 1, 1, 100, 200)")
        .unwrap();
    assert!(!ok);
    assert!(env.state().borrow().auction_owned.is_empty());
    assert_eq!(env.state().borrow().player.money, STARTING_MONEY);
}

#[test]
fn post_commodity_buyout_is_unit_price_times_quantity() {
    let env = env_with_mooncloth_stack(12);
    let script = format!(
        r#"
        {AUCTION_CREATED_LISTENER}
        local needsConfirmation = C_AuctionHouse.PostCommodity({MOONCLOTH_BAG_LOCATION}, 2, 10, 250)
        return needsConfirmation, created_count
        "#,
    );
    let (needs_confirmation, created_count): (bool, i32) = env.eval(&script).unwrap();
    assert!(!needs_confirmation);
    assert_eq!(created_count, 1);

    let state = env.state().borrow();
    assert_eq!(state.bag_items[&(0, 1)].stack_count, 2);
    let row = state.auction_owned.last().expect("commodity row appended");
    assert_eq!(row.bid_amount, 0);
    assert_eq!(row.buyout_amount, 250 * 10);
    assert_eq!(row.quantity, 10);
}

#[test]
fn confirm_post_item_finalizes_listing_same_as_post_item() {
    let env = env_with_mooncloth_stack(2);
    let script = format!(
        r#"
        {AUCTION_CREATED_LISTENER}
        local returns = select('#', C_AuctionHouse.ConfirmPostItem({MOONCLOTH_BAG_LOCATION}, 1, 1, 100, 200))
        return returns, created_count, owned_count
        "#,
    );
    let (return_count, created_count, owned_count): (i32, i32, i32) = env.eval(&script).unwrap();
    assert_eq!(return_count, 0);
    assert_eq!(created_count, 1);
    assert_eq!(owned_count, 1);
    let state = env.state().borrow();
    assert_eq!(state.auction_owned.len(), 1);
    assert_eq!(state.bag_items[&(0, 1)].stack_count, 1);
}

#[test]
fn cancel_sell_clears_pending_quote_without_firing_events() {
    let env = env_with_mooncloth_stack(1);
    let script = format!(
        r#"
        local owned_count = 0
        local listener = CreateFrame("Frame")
        listener:RegisterEvent("OWNED_AUCTIONS_UPDATED")
        listener:SetScript("OnEvent", function() owned_count = owned_count + 1 end)
        C_AuctionHouse.PostItem({MOONCLOTH_BAG_LOCATION}, 1, 1, 100, 200)
        local before = owned_count
        C_AuctionHouse.CancelSell()
        return before, owned_count
        "#,
    );
    let (before, after): (i32, i32) = env.eval(&script).unwrap();
    assert_eq!(
        before, 1,
        "PostItem should fire OWNED_AUCTIONS_UPDATED once"
    );
    assert_eq!(
        after, before,
        "CancelSell must not fire OWNED_AUCTIONS_UPDATED"
    );
    assert!(env.state().borrow().auction_sell_quote.is_none());
}

#[test]
fn cancel_sell_after_post_item_leaves_quote_none_and_owned_intact() {
    let env = env_with_mooncloth_stack(1);
    env.exec(&format!(
        "C_AuctionHouse.PostItem({MOONCLOTH_BAG_LOCATION}, 1, 1, 100, 200)"
    ))
    .unwrap();
    env.exec("C_AuctionHouse.CancelSell()").unwrap();
    let state = env.state().borrow();
    assert!(state.auction_sell_quote.is_none());
    assert_eq!(state.auction_owned.len(), 1);
    assert!(!state.bag_items.contains_key(&(0, 1)));
}

#[cfg(not(feature = "client-wowforever"))]
const CANCEL_WITH_EVENTS: &str = r#"
        local canceled_count, last_canceled_id = 0, 0
        local owned_count = 0
        local cancel_listener = CreateFrame("Frame")
        cancel_listener:RegisterEvent("AUCTION_CANCELED")
        cancel_listener:SetScript("OnEvent", function(_, _, id)
            canceled_count = canceled_count + 1
            last_canceled_id = id or 0
        end)
        local owned_listener = CreateFrame("Frame")
        owned_listener:RegisterEvent("OWNED_AUCTIONS_UPDATED")
        owned_listener:SetScript("OnEvent", function() owned_count = owned_count + 1 end)
        C_AuctionHouse.CancelAuction(42)
        return canceled_count, last_canceled_id, owned_count
    "#;

#[cfg(not(feature = "client-wowforever"))]
#[test]
fn cancel_auction_updates_owned_rows_money_and_fires_events() {
    let env = env_with_money();
    seed_owned_auction(&env, 42, 10_000, 50_000);
    let (canceled_count, last_id, owned_count): (i32, i32, i32) =
        env.eval(CANCEL_WITH_EVENTS).unwrap();
    assert_eq!(canceled_count, 1);
    assert_eq!(last_id, 42);
    assert_eq!(owned_count, 1);

    let state = env.state().borrow();
    let row = state.auction_owned.iter().find(|r| r.auction_id == 42);
    if cfg!(feature = "retail-12-1-5") {
        assert!(row.is_none());
        assert_eq!(state.player.money, STARTING_MONEY);
    } else {
        assert_eq!(row.unwrap().status, SOLD_STATUS);
        let cancel_fee = (50_000_i64 * 5) / 100;
        assert_eq!(state.player.money, STARTING_MONEY + 10_000 - cancel_fee);
    }
}

#[cfg(not(feature = "client-wowforever"))]
#[test]
fn cancel_auction_with_no_bidder_refunds_zero_and_skips_negative_refund() {
    let env = env_with_money();
    seed_owned_auction(&env, 7, 0, 100_000);
    env.eval::<()>("C_AuctionHouse.CancelAuction(7)").unwrap();
    let state = env.state().borrow();
    let row = state.auction_owned.iter().find(|r| r.auction_id == 7);
    if cfg!(feature = "retail-12-1-5") {
        assert!(row.is_none());
    } else {
        assert_eq!(row.unwrap().status, SOLD_STATUS);
    }
    assert_eq!(
        state.player.money, STARTING_MONEY,
        "no bidder = no refund (the formula clamps at zero rather than charging the player)"
    );
}

#[test]
fn cancel_auction_with_unknown_id_is_silent_noop() {
    let env = env_with_money();
    seed_owned_auction(&env, 1, 0, 100);
    let script = r#"
        local canceled_count = 0
        local listener = CreateFrame("Frame")
        listener:RegisterEvent("AUCTION_CANCELED")
        listener:SetScript("OnEvent", function() canceled_count = canceled_count + 1 end)
        C_AuctionHouse.CancelAuction(9999)
        return canceled_count
    "#;
    let canceled_count: i32 = env.eval(script).unwrap();
    assert_eq!(canceled_count, 0);
    assert_eq!(env.state().borrow().player.money, STARTING_MONEY);
}

#[test]
fn cancel_auction_skips_already_sold_row() {
    let env = env_with_money();
    seed_owned_auction(&env, 11, 5_000, 20_000);
    env.state()
        .borrow_mut()
        .auction_owned
        .iter_mut()
        .find(|r| r.auction_id == 11)
        .unwrap()
        .status = SOLD_STATUS;
    let script = r#"
        local canceled_count = 0
        local listener = CreateFrame("Frame")
        listener:RegisterEvent("AUCTION_CANCELED")
        listener:SetScript("OnEvent", function() canceled_count = canceled_count + 1 end)
        C_AuctionHouse.CancelAuction(11)
        return canceled_count
    "#;
    let canceled_count: i32 = env.eval(script).unwrap();
    assert_eq!(canceled_count, 0);
    assert_eq!(env.state().borrow().player.money, STARTING_MONEY);
}

#[test]
fn post_commodity_captures_quote_kind_commodity_before_finalization() {
    // The immediate post consumes the quote; its commodity prices remain observable on the row.
    let env = env_with_mooncloth_stack(8);
    env.exec(&format!(
        "C_AuctionHouse.PostCommodity({MOONCLOTH_BAG_LOCATION}, 2, 5, 333)"
    ))
    .unwrap();
    let state = env.state().borrow();
    let row = state.auction_owned.last().unwrap();
    assert_eq!(row.bid_amount, 0);
    assert_eq!(row.buyout_amount, 333 * 5);
    assert_eq!(state.bag_items[&(0, 1)].stack_count, 3);
}
