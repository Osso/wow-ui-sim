use super::{SECONDS_48_HOURS, TIME_LEFT_BAND_VERY_LONG, read_optional_money_arg};
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::{borrow_state, borrow_state_mut, create_string, table_get};
use crate::lua_api::state::{AuctionRowInfo, BidAuction, ItemSearchKey, SimState};
use crate::lua_api::state_types::auction_house::needed_auction_money;
use crate::lua_api::state_types::letter_stationery::AUCTION_STATIONERY;
use crate::lua_api::state_types::{BuyerInvoice, MailAttachment};
use crate::lua_bridge::FromStack;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

const BID_ADDED: &str = "BID_ADDED";
const BIDS_UPDATED: &str = "BIDS_UPDATED";
const OWNED_AUCTION_BIDDER_INFO_RECEIVED: &str = "OWNED_AUCTION_BIDDER_INFO_RECEIVED";
fn dispatch_bid_added(state: &mut LuaState, auction_id: i64) -> LuaResult<()> {
    dispatch_event_now(state, BID_ADDED, &[Val::Num(auction_id as f64)])
}

fn dispatch_bids_updated(state: &mut LuaState) -> LuaResult<()> {
    dispatch_event_now(state, BIDS_UPDATED, &[])
}

fn dispatch_owned_auction_bidder_info_received(
    state: &mut LuaState,
    auction_id: i32,
) -> LuaResult<()> {
    dispatch_event_now(
        state,
        OWNED_AUCTION_BIDDER_INFO_RECEIVED,
        &[Val::Num(auction_id as f64)],
    )
}

fn search_bid_record(sim: &SimState, auction_id: i64) -> Option<BidAuction> {
    sim.auction_item_searches.iter().find_map(|(key, bucket)| {
        let row = bucket
            .entries
            .iter()
            .find(|row| row.auction_id == auction_id)?;
        Some(BidAuction {
            auction_id: auction_id as i32,
            item_id: key.0,
            item_level: key.1,
            quantity: row.quantity,
            bid_amount: row.bid_amount.unwrap_or(0),
            buyout_amount: row.buyout_amount.unwrap_or(0),
            time_left: row.time_left,
            time_left_seconds: row.time_left_seconds,
            bidder: row.bidder.clone(),
        })
    })
}

fn owned_bid_record(sim: &SimState, auction_id: i64) -> Option<BidAuction> {
    let row = sim
        .auction_owned
        .iter()
        .find(|row| i64::from(row.auction_id) == auction_id)?;
    Some(BidAuction {
        auction_id: row.auction_id,
        item_id: row.item_id,
        item_level: row.item_level,
        quantity: row.quantity,
        bid_amount: row.bid_amount,
        buyout_amount: row.buyout_amount,
        time_left: row.time_left,
        time_left_seconds: row.time_left_seconds,
        bidder: None,
    })
}

fn browse_bid_record(sim: &SimState, auction_id: i64) -> Option<BidAuction> {
    let row = sim
        .auction_browse_results
        .iter()
        .find(|row| row.auction_id == Some(auction_id))?;
    let info = sim.auction_index.get(&auction_id)?;
    Some(BidAuction {
        auction_id: auction_id as i32,
        item_id: row.item_id,
        item_level: row.item_level,
        quantity: row.total_quantity,
        bid_amount: info.bid_amount,
        buyout_amount: info.buyout_amount,
        time_left: TIME_LEFT_BAND_VERY_LONG,
        time_left_seconds: SECONDS_48_HOURS,
        bidder: None,
    })
}

fn read_bid_target(state: &LuaState, auction_id: i64) -> LuaResult<Option<BidAuction>> {
    let sim = borrow_state(state)?;
    let mut row = search_bid_record(&sim, auction_id)
        .or_else(|| owned_bid_record(&sim, auction_id))
        .or_else(|| browse_bid_record(&sim, auction_id));
    if let Some(row) = row.as_mut().filter(|row| row.bidder.is_none()) {
        copy_known_bidder(&sim, row);
    }
    Ok(row)
}

/// The own and browse lists do not name the bidder; the bid list does.
fn copy_known_bidder(sim: &SimState, row: &mut BidAuction) {
    let known = sim
        .auction_bids
        .iter()
        .find(|bid| bid.auction_id == row.auction_id && bid.bidder.is_some());
    if let Some(known) = known {
        row.bid_amount = known.bid_amount;
        row.bidder.clone_from(&known.bidder);
    }
}

fn needed_money(sim: &SimState, row: &BidAuction, price: i64) -> i64 {
    let player = crate::lua_api::globals::unit_misc::guid_for_unit(sim, "player");
    needed_auction_money(price, row.bid_amount, row.bidder.as_ref() == Some(&player))
}

// INFERRED (R88h201): settle the simulator's local bid once. Native service
// handling of an independently repeated request is unknown.
fn settle_item_bid(sim: &mut SimState, mut row: BidAuction, amount: i64) -> bool {
    let needed = needed_money(sim, &row, amount);
    let player = crate::lua_api::globals::unit_misc::guid_for_unit(sim, "player");
    let active = sim
        .auction_bids
        .iter()
        .position(|bid| bid.auction_id == row.auction_id);
    let already_bid = active.is_some_and(|index| sim.auction_bids[index].bid_amount >= amount);
    let already_leading = row.bidder.as_ref() == Some(&player) && row.bid_amount >= amount;
    if already_bid || already_leading {
        return false;
    }
    row.bid_amount = amount;
    row.bidder = Some(player);
    update_listing_bid(sim, &row);
    sim.player.money -= needed;
    if let Some(index) = active {
        sim.auction_bids[index] = row;
    } else {
        sim.auction_bids.push(row);
    }
    true
}

fn update_listing_bid(sim: &mut SimState, bid: &BidAuction) {
    let auction_id = i64::from(bid.auction_id);
    if let Some(listing) = sim.auction_item_searches.values_mut().find_map(|bucket| {
        bucket
            .entries
            .iter_mut()
            .find(|entry| entry.auction_id == auction_id)
    }) {
        listing.bid_amount = Some(bid.bid_amount);
        listing.bidder.clone_from(&bid.bidder);
    }
    if let Some(indexed) = sim.auction_index.get_mut(&auction_id) {
        indexed.bid_amount = bid.bid_amount;
    }
}

fn publish_item_bid(state: &mut LuaState, auction_id: i64) -> LuaResult<()> {
    let key = borrow_state(state)?
        .auction_item_searches
        .iter()
        .find_map(|(key, bucket)| {
            bucket
                .entries
                .iter()
                .any(|entry| entry.auction_id == auction_id)
                .then_some(*key)
        });
    if let Some(key) = key {
        let item_key = super::push_item_key_table_from_search_key(state, key);
        dispatch_event_now(
            state,
            "ITEM_SEARCH_RESULTS_UPDATED",
            &[item_key, Val::Num(auction_id as f64)],
        )?;
    }
    dispatch_bid_added(state, auction_id)?;
    dispatch_bids_updated(state)?;
    dispatch_event_now(state, "PLAYER_MONEY", &[])?;
    let bid_placed = auction_enum(state, "AuctionHouseNotification", "BidPlaced");
    dispatch_event_now(state, "AUCTION_HOUSE_SHOW_NOTIFICATION", &[bid_placed])
}

fn auction_enum(state: &mut LuaState, name: &str, member: &str) -> Val {
    let enums = crate::c_api::global_val(state, "Enum");
    let values = table_get(state, enums, name);
    table_get(state, values, member)
}

pub fn c_auction_house_place_bid(state: &mut LuaState) -> LuaResult<u32> {
    let auction_id = i64::from_stack(state, 1)?;
    let bid_amount = read_optional_money_arg(state, 2)?;
    let Some(row) = read_bid_target(state, auction_id)? else {
        state.push(Val::Bool(false));
        return Ok(1);
    };
    let accepted = settle_bid_or_buyout(state, auction_id, row, bid_amount)?;
    state.push(Val::Bool(accepted));
    Ok(1)
}

fn settle_bid_or_buyout(
    state: &mut LuaState,
    auction_id: i64,
    row: BidAuction,
    amount: i64,
) -> LuaResult<bool> {
    let buyout = row.buyout_amount > 0 && amount >= row.buyout_amount;
    let price = if buyout { row.buyout_amount } else { amount };
    if !buyout && price < minimum_bid(&*borrow_state(state)?, auction_id) {
        refuse_bid(state, publish_bid_below_minimum)?;
        return Ok(false);
    }
    let (needed, money) = {
        let sim = borrow_state(state)?;
        (needed_money(&sim, &row, price), sim.player.money)
    };
    if money < needed {
        refuse_bid(state, publish_insufficient_funds)?;
        return Ok(false);
    }
    if buyout {
        return settle_item_buyout(state, auction_id, price, needed);
    }
    let accepted = settle_item_bid(&mut *borrow_state_mut(state)?, row, price);
    if accepted {
        publish_item_bid(state, auction_id)?;
    }
    Ok(accepted)
}

/// The minimum bid that the search results give for the listing.
fn minimum_bid(sim: &SimState, auction_id: i64) -> i64 {
    sim.auction_item_searches
        .values()
        .flat_map(|bucket| &bucket.entries)
        .find(|entry| entry.auction_id == auction_id)
        .and_then(|entry| entry.min_bid)
        .unwrap_or(0)
}

/// The original Buyout dialog installs its event handler after `PlaceBid` returns.
fn refuse_bid(state: &mut LuaState, publish: fn(&mut LuaState) -> LuaResult<u32>) -> LuaResult<()> {
    crate::lua_api::timer_layout::defer_rust_event(
        state,
        publish,
        "C_AuctionHouse.ItemPurchaseRejected",
    )?;
    Ok(())
}

// INFERRED R88h149: purchase settlement is local and mail delivery is immediate.
// Queue the completion reply so the original popup can install its event handler.
fn settle_item_buyout(
    state: &mut LuaState,
    auction_id: i64,
    price: i64,
    needed: i64,
) -> LuaResult<bool> {
    let key = complete_item_buyout(&mut *borrow_state_mut(state)?, auction_id, price, needed);
    let Some(key) = key else { return Ok(false) };
    borrow_state_mut(state)?
        .auction_item_purchase_replies
        .push((auction_id, key));
    crate::lua_api::timer_layout::defer_rust_event(
        state,
        publish_item_purchase_replies,
        "C_AuctionHouse.ItemPurchaseCompleted",
    )?;
    Ok(true)
}

fn publish_insufficient_funds(state: &mut LuaState) -> LuaResult<u32> {
    publish_auction_error(state, "NotEnoughMoney")
}

fn publish_bid_below_minimum(state: &mut LuaState) -> LuaResult<u32> {
    publish_auction_error(state, "MinBid")
}

/// VERIFIED (474): the event and its payload on Retail, PTR, Forever and Mists.
fn publish_auction_error(state: &mut LuaState, member: &str) -> LuaResult<u32> {
    let error = auction_enum(state, "AuctionHouseError", member);
    dispatch_event_now(state, "AUCTION_HOUSE_SHOW_ERROR", &[error])?;
    Ok(0)
}

fn publish_item_purchase_replies(state: &mut LuaState) -> LuaResult<u32> {
    let replies = std::mem::take(&mut borrow_state_mut(state)?.auction_item_purchase_replies);
    for (auction_id, key) in replies {
        let item_key = super::push_item_key_table_from_search_key(state, key);
        dispatch_event_now(state, "ITEM_SEARCH_RESULTS_UPDATED", &[item_key])?;
        dispatch_event_now(state, "AUCTION_HOUSE_BROWSE_RESULTS_UPDATED", &[])?;
        dispatch_event_now(state, "PLAYER_MONEY", &[])?;
        dispatch_event_now(state, "MAIL_INBOX_UPDATE", &[])?;
        dispatch_event_now(
            state,
            "AUCTION_HOUSE_PURCHASE_COMPLETED",
            &[Val::Num(auction_id as f64)],
        )?;
    }
    Ok(0)
}

fn complete_item_buyout(
    sim: &mut SimState,
    auction_id: i64,
    price: i64,
    needed: i64,
) -> Option<ItemSearchKey> {
    let (key, position) = sim.auction_item_searches.iter().find_map(|(key, bucket)| {
        let index = bucket
            .entries
            .iter()
            .position(|entry| entry.auction_id == auction_id)?;
        Some((*key, index))
    })?;
    let bucket = sim.auction_item_searches.get_mut(&key)?;
    let listing = bucket.entries.remove(position);
    sim.player.money -= needed;
    sim.auction_index.remove(&auction_id);
    sim.auction_bids
        .retain(|row| i64::from(row.auction_id) != auction_id);
    update_browse_after_buyout(sim, key);
    deliver_purchase_mail(sim, key.0 as u32, listing.quantity, price);
    Some(key)
}

fn update_browse_after_buyout(sim: &mut SimState, key: ItemSearchKey) {
    let entries = &sim.auction_item_searches[&key].entries;
    let quantity = entries.iter().map(|entry| entry.quantity).sum();
    let minimum = entries
        .iter()
        .map(|entry| entry.buyout_amount.unwrap_or(0))
        .min();
    sim.auction_browse_results.retain_mut(|row| {
        if (row.item_id, row.item_level) != (key.0, key.1) {
            return true;
        }
        let Some(minimum) = minimum else { return false };
        row.total_quantity = quantity;
        row.min_price = minimum;
        true
    });
}

fn deliver_purchase_mail(sim: &mut SimState, item_id: u32, count: i32, price: i64) {
    let id = sim.player.next_mail_id;
    sim.player.next_mail_id = id.saturating_add(1);
    let quality = sim.item_info(item_id).map_or(0, |item| item.quality as i32);
    let mut mail = crate::lua_api::globals::admin::build_mail(
        id,
        "Auction House".into(),
        "Auction won".into(),
        String::new(),
        0,
        vec![MailAttachment {
            item_id,
            count,
            quality,
            owned_item: None,
        }],
    );
    mail.stationery = AUCTION_STATIONERY;
    if crate::client_profile::ACTIVE.uses_retail_model() {
        // INFERRED R88h231: retain the purchase terms without asserting seller disclosure.
        mail.buyer_invoice = Some(BuyerInvoice {
            item_id,
            count,
            paid: price,
        });
    }
    sim.player.deliver_mail(mail);
}

pub fn c_auction_house_get_auction_info_by_id(state: &mut LuaState) -> LuaResult<u32> {
    let auction_id = i64::from_stack(state, 1)?;
    let info = borrow_state(state)?.auction_index.get(&auction_id).cloned();
    let Some(info) = info else { return Ok(0) };
    push_auction_row_info(state, &info);
    Ok(5)
}

fn push_auction_row_info(state: &mut LuaState, info: &AuctionRowInfo) {
    let owner = create_string(state, &info.owner);
    state.push(owner);
    state.push(Val::Num(info.bid_amount as f64));
    state.push(Val::Num(info.buyout_amount as f64));
    state.push(Val::Num(info.deposit as f64));
    state.push(Val::Num(info.consortium_cut as f64));
}

pub fn c_auction_house_request_owned_auction_bidder_info(state: &mut LuaState) -> LuaResult<u32> {
    let auction_id = i32::from_stack(state, 1)?;
    dispatch_owned_auction_bidder_info_received(state, auction_id)?;
    state.push(Val::Bool(true));
    Ok(1)
}
