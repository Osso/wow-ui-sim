use super::{
    SECONDS_48_HOURS, TIME_LEFT_BAND_VERY_LONG, deduct_player_money, read_optional_money_arg,
};
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::{borrow_state, borrow_state_mut, create_string};
use crate::lua_api::state::{AuctionRowInfo, BidAuction};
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

fn read_bid_target_buyout(state: &mut LuaState, auction_id: i64) -> LuaResult<Option<i64>> {
    let sim = borrow_state(state)?;
    if let Some(info) = sim.auction_index.get(&auction_id) {
        return Ok(Some(info.buyout_amount));
    }
    let from_owned = sim
        .auction_owned
        .iter()
        .find(|row| row.auction_id as i64 == auction_id)
        .map(|row| row.buyout_amount);
    if let Some(buyout) = from_owned {
        return Ok(Some(buyout));
    }
    let from_searches = sim.auction_item_searches.values().find_map(|bucket| {
        bucket
            .entries
            .iter()
            .find(|entry| entry.auction_id == auction_id)
            .map(|entry| entry.buyout_amount)
    });
    Ok(from_searches)
}

fn append_bid_record(
    state: &mut LuaState,
    auction_id: i64,
    bid_amount: i64,
    buyout_amount: i64,
) -> LuaResult<()> {
    let mut sim = borrow_state_mut(state)?;
    let bidder_name = sim.player.name.clone();
    sim.auction_bids.push(BidAuction {
        auction_id: auction_id as i32,
        item_id: 0,
        item_level: 0,
        quantity: 1,
        bid_amount,
        buyout_amount,
        time_left: TIME_LEFT_BAND_VERY_LONG,
        time_left_seconds: SECONDS_48_HOURS,
        bidder: Some(bidder_name),
    });
    Ok(())
}

pub(super) fn c_auction_house_place_bid(state: &mut LuaState) -> LuaResult<u32> {
    let auction_id = i64::from_stack(state, 1)?;
    let bid_amount = read_optional_money_arg(state, 2)?;
    let Some(buyout_amount) = read_bid_target_buyout(state, auction_id)? else {
        state.push(Val::Bool(false));
        return Ok(1);
    };
    append_bid_record(state, auction_id, bid_amount, buyout_amount)?;
    deduct_player_money(state, bid_amount)?;
    dispatch_bid_added(state, auction_id)?;
    dispatch_bids_updated(state)?;
    state.push(Val::Bool(true));
    Ok(1)
}

pub(super) fn c_auction_house_get_auction_info_by_id(state: &mut LuaState) -> LuaResult<u32> {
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

pub(super) fn c_auction_house_request_owned_auction_bidder_info(
    state: &mut LuaState,
) -> LuaResult<u32> {
    let auction_id = i32::from_stack(state, 1)?;
    dispatch_owned_auction_bidder_info_received(state, auction_id)?;
    state.push(Val::Bool(true));
    Ok(1)
}
