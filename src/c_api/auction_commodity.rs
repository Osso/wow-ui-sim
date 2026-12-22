//! State and replies for the C_AuctionHouse commodity purchase flow.

use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::{borrow_state, borrow_state_mut};
use crate::lua_api::state::{CommodityPurchaseQuote, CommoditySearchResultInfo};
use crate::lua_api::timer_layout::defer_rust_event;
use crate::lua_bridge::FromStack;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};
use sim_inventory::BagItem;

// Existing simulator quote window; native hold time is not established by R88h142.
const QUOTE_SECONDS: f64 = 15.0;
const PURCHASE_BAG_SLOT: (i32, i32) = (4, 0);

pub(crate) fn queue_results_received(state: &mut LuaState, item_id: i32) -> LuaResult<()> {
    let should_queue = {
        let sim = borrow_state(state)?;
        !sim.auction_commodity_reply_queued && sim.auction_commodity_searches.contains_key(&item_id)
    };
    if should_queue {
        defer_rust_event(
            state,
            publish_results_received,
            "C_AuctionHouse.CommodityResultsReady",
        )?;
        borrow_state_mut(state)?.auction_commodity_reply_queued = true;
    }
    Ok(())
}

fn publish_results_received(state: &mut LuaState) -> LuaResult<u32> {
    let result = dispatch_event_now(state, "COMMODITY_SEARCH_RESULTS_RECEIVED", &[]);
    borrow_state_mut(state)?.auction_commodity_reply_queued = false;
    result?;
    Ok(0)
}

pub(crate) fn start_purchase(state: &mut LuaState) -> LuaResult<u32> {
    let (item_id, quantity) = read_purchase(state)?;
    let quote = build_quote(state, item_id, quantity)?;
    let total = quote.as_ref().map(|quote| quote.total_price);
    borrow_state_mut(state)?.commodity_purchase_quote = quote;
    if let Some(total) = total {
        publish_quote(state, quantity, total)?;
    } else {
        dispatch_event_now(state, "COMMODITY_PRICE_UNAVAILABLE", &[])?;
    }
    Ok(0)
}

fn build_quote(
    state: &LuaState,
    item_id: i32,
    quantity: i32,
) -> LuaResult<Option<CommodityPurchaseQuote>> {
    let sim = borrow_state(state)?;
    let Some(bucket) = sim.auction_commodity_searches.get(&item_id) else {
        return Ok(None);
    };
    let expires_at = sim.clock_elapsed().as_secs_f64() + QUOTE_SECONDS;
    Ok(
        quote_total(&bucket.entries, quantity).map(|total_price| CommodityPurchaseQuote {
            item_id,
            quantity,
            total_price,
            expires_at,
        }),
    )
}

fn publish_quote(state: &mut LuaState, quantity: i32, total: i64) -> LuaResult<()> {
    // INFERRED (R88h142): integer, rounded-up weighted unit price.
    let units = i64::from(quantity);
    let unit = total / units + i64::from(total % units != 0);
    dispatch_event_now(
        state,
        "COMMODITY_PRICE_UPDATED",
        &[Val::Num(unit as f64), Val::Num(total as f64)],
    )
}

pub(crate) fn confirm_purchase(state: &mut LuaState) -> LuaResult<u32> {
    let (item_id, quantity) = read_purchase(state)?;
    if commit_purchase(state, item_id, quantity)? {
        dispatch_event_now(state, "COMMODITY_PURCHASE_SUCCEEDED", &[])?;
        dispatch_event_now(
            state,
            "COMMODITY_PURCHASED",
            &[Val::Num(item_id as f64), Val::Num(quantity as f64)],
        )?;
    } else {
        dispatch_event_now(state, "COMMODITY_PURCHASE_FAILED", &[])?;
    }
    Ok(0)
}

pub(crate) fn cancel_purchase(state: &mut LuaState) -> LuaResult<u32> {
    borrow_state_mut(state)?.commodity_purchase_quote = None;
    Ok(0)
}

pub(crate) fn quote_duration_remaining(state: &mut LuaState) -> LuaResult<u32> {
    let seconds = {
        let sim = borrow_state(state)?;
        let now = sim.clock_elapsed().as_secs_f64();
        sim.commodity_purchase_quote
            .as_ref()
            .map_or(0.0, |quote| (quote.expires_at - now).ceil().max(0.0))
    };
    state.push(Val::Num(seconds));
    Ok(1)
}

fn read_purchase(state: &LuaState) -> LuaResult<(i32, i32)> {
    Ok((i32::from_stack(state, 1)?, i32::from_stack(state, 2)?))
}

fn quote_total(listings: &[CommoditySearchResultInfo], quantity: i32) -> Option<i64> {
    if quantity <= 0 {
        return None;
    }
    let mut remaining = quantity;
    let mut total = 0i64;
    let mut ordered = listings.iter().collect::<Vec<_>>();
    ordered.sort_by_key(|lot| lot.unit_price);
    for lot in ordered {
        let taken = buyable_quantity(lot).min(remaining);
        if taken > 0 {
            let cost = lot.unit_price.checked_mul(i64::from(taken))?;
            total = total.checked_add(cost)?;
            remaining -= taken;
        }
        if remaining == 0 {
            return Some(total);
        }
    }
    None
}

fn buyable_quantity(lot: &CommoditySearchResultInfo) -> i32 {
    if lot.unit_price < 0 {
        return 0;
    }
    (lot.quantity - lot.num_owner_items).max(0)
}

fn commit_purchase(state: &LuaState, item_id: i32, quantity: i32) -> LuaResult<bool> {
    let mut sim = borrow_state_mut(state)?;
    let Some(quote) = sim.commodity_purchase_quote.take() else {
        return Ok(false);
    };
    if quote.item_id != item_id
        || quote.quantity != quantity
        || quote.expires_at <= sim.clock_elapsed().as_secs_f64()
    {
        return Ok(false);
    }
    if sim.player.money < quote.total_price {
        return Ok(false);
    }
    let Some(bucket) = sim.auction_commodity_searches.get_mut(&item_id) else {
        return Ok(false);
    };
    if quote_total(&bucket.entries, quantity) != Some(quote.total_price) {
        return Ok(false);
    }
    drain_listings(&mut bucket.entries, quantity);
    sim.player.money -= quote.total_price;
    deposit_purchase(&mut sim, item_id as u32, quantity);
    Ok(true)
}

fn drain_listings(listings: &mut Vec<CommoditySearchResultInfo>, quantity: i32) {
    let mut remaining = quantity;
    listings.sort_by_key(|lot| lot.unit_price);
    listings.retain_mut(|lot| {
        let taken = buyable_quantity(lot).min(remaining);
        lot.quantity -= taken;
        remaining -= taken;
        lot.quantity > 0
    });
}

fn deposit_purchase(sim: &mut crate::lua_api::state::SimState, item_id: u32, quantity: i32) {
    use std::collections::hash_map::Entry;
    let new_stack = || BagItem {
        item_id,
        stack_count: quantity,
        hyperlink: None,
        durability: None,
        applied_transmog: None,
        owned_identity: None,
    };
    match sim.bag_items.entry(PURCHASE_BAG_SLOT) {
        Entry::Occupied(mut entry) if entry.get().item_id == item_id => {
            entry.get_mut().stack_count += quantity
        }
        Entry::Occupied(mut entry) => {
            entry.insert(new_stack());
        }
        Entry::Vacant(entry) => {
            entry.insert(new_stack());
        }
    }
    sim.new_bag_items.insert(PURCHASE_BAG_SLOT);
}
