//! Posting, bidding, cancelling and the sell slot of the classic auction frames.
//! The simulated server answers at once.

use super::reads::{duration_hours, sell_price, stack_deposit};
use super::rows::{self, LegacyRow};
use super::{BIDDER_LIST_UPDATE, ITEM_LIST_UPDATE, OWNED_LIST_UPDATE, number_arg, string_arg};
use crate::c_api::cursor_hold;
use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::SimState;
use crate::lua_api::globals::real::cursor_model;
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::globals::unit_misc::existing_guid_for_unit;
use crate::lua_api::methods::{borrow_state, borrow_state_mut};
use crate::lua_api::state::{AuctionRowInfo, BagItem, BidAuction, CursorItemOrigin, OwnedAuction};
use crate::lua_api::state_types::MailAttachment;
use crate::lua_api::state_types::letter_stationery::AUCTION_STATIONERY;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, RustFn, Val};

const STATUS_ACTIVE: i32 = 0;
const TIME_LEFT_VERY_LONG: i32 = 4;
const HOUR: i64 = 60 * 60;

pub(super) const GLOBALS: &[(&str, RustFn)] = &[
    ("PostAuction", post_auction),
    ("StartAuction", start_auction),
    ("CancelSell", cancel_sell),
    ("PlaceAuctionBid", place_auction_bid),
    ("CancelAuction", cancel_auction),
    ("ClickAuctionSellItemButton", click_auction_sell_item_button),
];

/// The arguments `PostAuction` and `StartAuction` share.
struct PostRequest {
    start_bid: i64,
    buyout: i64,
    /// 1, 2 or 3: 12, 24 or 48 hours.
    duration: i64,
    stack_size: i64,
    num_stacks: i64,
}

impl PostRequest {
    fn read(state: &LuaState) -> Self {
        Self {
            start_bid: number_arg(state, 1).unwrap_or(0),
            buyout: number_arg(state, 2).unwrap_or(0),
            duration: number_arg(state, 3).unwrap_or(3).clamp(1, 3),
            stack_size: number_arg(state, 4).unwrap_or(1),
            num_stacks: number_arg(state, 5).unwrap_or(1),
        }
    }
}

/// Returns whether the auctions were created, so the frame clears its post.
fn post_auction(state: &mut LuaState) -> LuaResult<u32> {
    let posted = post(state)?;
    state.push(Val::Bool(posted));
    Ok(1)
}

/// The Wrath form of `PostAuction`.
fn start_auction(state: &mut LuaState) -> LuaResult<u32> {
    post(state)?;
    Ok(0)
}

fn post(state: &mut LuaState) -> LuaResult<bool> {
    let request = PostRequest::read(state);
    let posted = create_listings(&mut *borrow_state_mut(state)?, &request);
    match posted {
        None => Ok(false),
        Some(false) => {
            refuse_unaffordable(state)?;
            Ok(false)
        }
        Some(true) => {
            dispatch_event_now(state, "PLAYER_MONEY", &[])?;
            crate::c_api::owned_stock::publish_owned_counts(state)?;
            dispatch_event_now(state, "NEW_AUCTION_UPDATE", &[])?;
            dispatch_event_now(state, OWNED_LIST_UPDATE, &[])?;
            Ok(true)
        }
    }
}

/// `None` without a sell item, `Some(false)` without money for the deposit.
fn create_listings(sim: &mut SimState, request: &PostRequest) -> Option<bool> {
    let item = sim.auction_sell_item.clone()?;
    let available = i64::from(item.stack_count.max(1));
    let size = request.stack_size.clamp(1, available);
    let stacks = request.num_stacks.clamp(1, available / size);
    let deposit = stack_deposit(request.duration, sell_price(sim, item.item_id), size);
    if !pay(sim, deposit.saturating_mul(stacks)) {
        return Some(false);
    }
    // `size * stacks` never exceeds the `i32` stack count.
    let listed = stack_of(&item, size as i32, stacks == 1);
    for _ in 0..stacks {
        add_listing(sim, request, listed.clone(), deposit);
    }
    let left = item.stack_count - (size * stacks) as i32;
    sim.auction_sell_item = (left > 0).then(|| stack_of(&item, left, false));
    Some(true)
}

/// A stack of `item`; only an unsplit stack keeps the owned identity.
fn stack_of(item: &BagItem, count: i32, keep_identity: bool) -> BagItem {
    let whole = keep_identity && count == item.stack_count;
    BagItem {
        stack_count: count,
        owned_identity: item.owned_identity.filter(|_| whole),
        ..item.clone()
    }
}

fn add_listing(sim: &mut SimState, request: &PostRequest, item: BagItem, deposit: i64) {
    let auction_id = next_auction_id(sim);
    let item_level = item_level(sim, item.item_id);
    sim.auction_owned.push(OwnedAuction {
        auction_id,
        item_id: item.item_id as i32,
        item_level,
        quantity: item.stack_count,
        bid_amount: 0,
        buyout_amount: request.buyout,
        status: STATUS_ACTIVE,
        time_left: TIME_LEFT_VERY_LONG,
        time_left_seconds: duration_hours(request.duration) * HOUR,
    });
    let info = AuctionRowInfo {
        owner: sim.player.name.clone(),
        bid_amount: request.start_bid,
        buyout_amount: request.buyout,
        deposit,
        consortium_cut: 0,
    };
    sim.auction_index.insert(i64::from(auction_id), info);
    sim.auction_posted_items.insert(auction_id, item);
}

fn next_auction_id(sim: &SimState) -> i32 {
    let owned = sim
        .auction_owned
        .iter()
        .map(|row| i64::from(row.auction_id));
    let indexed = sim.auction_index.keys().copied();
    let highest = owned.chain(indexed).max().unwrap_or(0);
    i32::try_from(highest + 1).unwrap_or(i32::MAX)
}

fn item_level(sim: &SimState, item_id: u32) -> i32 {
    sim.item_info(item_id)
        .map_or(0, |item| i32::from(item.item_level))
}

fn pay(sim: &mut SimState, amount: i64) -> bool {
    let affordable = sim.player.money >= amount;
    if affordable {
        sim.player.money -= amount;
    }
    affordable
}

fn refuse_unaffordable(state: &mut LuaState) -> LuaResult<()> {
    let message = crate::c_api::global_val(state, "ERR_NOT_ENOUGH_MONEY");
    if ACTIVE == ClientProfile::Wrath {
        return dispatch_event_now(state, "UI_ERROR_MESSAGE", &[message]);
    }
    let code = crate::c_api::global_val(state, "LE_GAME_ERR_NOT_ENOUGH_MONEY");
    dispatch_event_now(state, "UI_ERROR_MESSAGE", &[code, message])
}

/// Posting completes inside the call, so there is no pending sale to cancel.
fn cancel_sell(_state: &mut LuaState) -> LuaResult<u32> {
    Ok(0)
}

enum BidOutcome {
    Ignored,
    Unaffordable,
    Bid(i64),
    Bought,
}

fn place_auction_bid(state: &mut LuaState) -> LuaResult<u32> {
    let list = string_arg(state, 1);
    let (Some(index), Some(amount)) = (number_arg(state, 2), number_arg(state, 3)) else {
        return Ok(0);
    };
    let outcome = settle_bid(&mut *borrow_state_mut(state)?, &list, index, amount);
    match outcome {
        BidOutcome::Ignored => {}
        BidOutcome::Unaffordable => refuse_unaffordable(state)?,
        BidOutcome::Bid(auction_id) => {
            dispatch_event_now(state, "PLAYER_MONEY", &[])?;
            dispatch_event_now(state, "BID_ADDED", &[Val::Num(auction_id as f64)])?;
            publish_bid_lists(state)?;
        }
        BidOutcome::Bought => {
            dispatch_event_now(state, "PLAYER_MONEY", &[])?;
            publish_bid_lists(state)?;
            publish_new_mail(state)?;
        }
    }
    Ok(0)
}

fn settle_bid(sim: &mut SimState, list: &str, index: i64, amount: i64) -> BidOutcome {
    let row = (list != "owner")
        .then(|| rows::row_at(sim, list, index))
        .flatten();
    let Some(row) = row else {
        return BidOutcome::Ignored;
    };
    let buyout = row.buyout > 0 && amount >= row.buyout;
    if !buyout && amount < row.required_bid() {
        return BidOutcome::Ignored;
    }
    let price = if buyout { row.buyout } else { amount };
    // The player's own standing bid is already paid.
    let standing = if row.high_bidder { row.bid } else { 0 };
    if !pay(sim, price - standing) {
        return BidOutcome::Unaffordable;
    }
    if buyout {
        buy_out(sim, list, &row);
        BidOutcome::Bought
    } else {
        record_bid(sim, &row, price);
        BidOutcome::Bid(row.auction_id)
    }
}

/// The listing ends and the item arrives by mail.
fn buy_out(sim: &mut SimState, list: &str, row: &LegacyRow) {
    if list == "list" {
        sim.auction_browse_results.remove(row.source);
    } else {
        sim.auction_browse_results
            .retain(|entry| entry.auction_id != Some(row.auction_id));
    }
    sim.auction_bids
        .retain(|bid| i64::from(bid.auction_id) != row.auction_id);
    sim.auction_index.remove(&row.auction_id);
    let attachment = auction_attachment(sim, row.item_id as u32, row.quantity);
    mail_item(sim, "Auction won", attachment);
}

fn record_bid(sim: &mut SimState, row: &LegacyRow, amount: i64) {
    let bid = BidAuction {
        auction_id: row.auction_id as i32,
        item_id: row.item_id,
        item_level: item_level(sim, row.item_id as u32),
        quantity: row.quantity,
        bid_amount: amount,
        buyout_amount: row.buyout,
        time_left: row.time_left,
        time_left_seconds: 48 * HOUR,
        bidder: existing_guid_for_unit(sim, "player"),
    };
    let existing = sim
        .auction_bids
        .iter()
        .position(|other| other.auction_id == bid.auction_id);
    match existing {
        Some(position) => sim.auction_bids[position] = bid,
        None => sim.auction_bids.push(bid),
    }
    if let Some(info) = sim.auction_index.get_mut(&row.auction_id) {
        info.bid_amount = amount;
    }
}

fn auction_attachment(sim: &SimState, item_id: u32, count: i32) -> MailAttachment {
    MailAttachment {
        item_id,
        count,
        quality: sim
            .item_info(item_id)
            .map_or(0, |item| i32::from(item.quality)),
        owned_item: None,
    }
}

fn mail_item(sim: &mut SimState, subject: &str, attachment: MailAttachment) {
    let id = sim.player.next_mail_id;
    sim.player.next_mail_id = id.saturating_add(1);
    let mut mail = crate::lua_api::globals::admin::build_mail(
        id,
        "Auction House".into(),
        subject.into(),
        String::new(),
        0,
        vec![attachment],
    );
    mail.stationery = AUCTION_STATIONERY;
    sim.player.deliver_mail(mail);
}

fn publish_bid_lists(state: &mut LuaState) -> LuaResult<()> {
    dispatch_event_now(state, BIDDER_LIST_UPDATE, &[])?;
    dispatch_event_now(state, ITEM_LIST_UPDATE, &[])
}

fn publish_new_mail(state: &mut LuaState) -> LuaResult<()> {
    dispatch_event_now(state, "MAIL_INBOX_UPDATE", &[])?;
    dispatch_event_now(state, "UPDATE_PENDING_MAIL", &[])
}

fn cancel_auction(state: &mut LuaState) -> LuaResult<u32> {
    let index = number_arg(state, 1).unwrap_or(0);
    let canceled = withdraw_listing(&mut *borrow_state_mut(state)?, index);
    if canceled {
        dispatch_event_now(state, OWNED_LIST_UPDATE, &[])?;
        publish_new_mail(state)?;
    }
    Ok(0)
}

/// Removes an active own auction and mails its item back.
fn withdraw_listing(sim: &mut SimState, index: i64) -> bool {
    let Some(row) = rows::row_at(sim, "owner", index) else {
        return false;
    };
    if row.sale_status != STATUS_ACTIVE {
        return false;
    }
    let removed = sim.auction_owned.remove(row.source);
    sim.auction_index.remove(&row.auction_id);
    let posted = sim.auction_posted_items.remove(&removed.auction_id);
    let mut attachment = auction_attachment(sim, row.item_id as u32, row.quantity);
    if let Some(item) = posted {
        attachment = auction_attachment(sim, item.item_id, item.stack_count);
        attachment.owned_item = Some(item);
    }
    mail_item(sim, "Auction cancelled", attachment);
    true
}

/// Swaps the cursor item and the sell slot.
fn click_auction_sell_item_button(state: &mut LuaState) -> LuaResult<u32> {
    let (placed, returned) = {
        let mut sim = borrow_state_mut(state)?;
        let held = cursor_hold::hand_over_held_item(&mut sim);
        if held.is_none() && sim.cursor_item.is_some() {
            return Ok(0);
        }
        let (item, source) = held.unzip();
        let returned = std::mem::replace(&mut sim.auction_sell_item, item);
        (source, returned)
    };
    if let Some(source) = placed {
        cursor_model::clear_and_announce(state)?;
        cursor_hold::publish_source(state, source)?;
    }
    if let Some(item) = returned {
        cursor_model::place_detached_item(state, item, CursorItemOrigin::Unknown)?;
        cursor_model::legacy_changed(state);
    }
    dispatch_event_now(state, "NEW_AUCTION_UPDATE", &[])?;
    Ok(0)
}

/// While the Auctions tab is shown, using a bag item puts it in the sell slot.
/// INFERRED from `SetAuctionsTabShowing` and reported client behavior.
pub(crate) fn use_bag_item(state: &mut LuaState, slot: (i32, i32)) -> LuaResult<bool> {
    if !borrow_state(state)?.legacy_auction.auctions_tab_showing {
        return Ok(false);
    }
    {
        let mut sim = borrow_state_mut(state)?;
        let Some(item) = sim.bag_items.remove(&slot) else {
            return Ok(false);
        };
        if let Some(previous) = sim.auction_sell_item.replace(item) {
            sim.bag_items.insert(slot, previous);
        }
    }
    crate::c_api::new_items::publish_bag_receipt(state, slot.0)?;
    dispatch_event_now(state, "NEW_AUCTION_UPDATE", &[])?;
    Ok(true)
}
