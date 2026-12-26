//! State and replies for the C_AuctionHouse commodity purchase flow.

use super::bag_placement::plan_placement;
use crate::lua_api::globals::state_backed_queries::{dispatch_event_now, dispatch_inventory_full};
use crate::lua_api::methods::{borrow_state, borrow_state_mut, create_string};
use crate::lua_api::state::{CommodityPurchaseQuote, CommoditySearchResultInfo, SimState};
use crate::lua_api::timer_layout::defer_rust_event;
use crate::lua_bridge::FromStack;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};
use sim_inventory::CARRIED_BAG_IDS;
use std::collections::BTreeSet;

// Existing simulator quote window; native hold time is not established by R88h142.
const QUOTE_SECONDS: f64 = 15.0;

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

/// The answer of the server to a purchase that the client sent.
enum PurchaseReply {
    /// The changed bags.
    Bought(BTreeSet<i32>),
    /// INFERRED: a purchase without room in the bags is refused and costs nothing.
    NoRoom,
    Failed,
}

/// VERIFIED on Retail, INFERRED elsewhere (clean room answer 287): without a matching quote the
/// client sends nothing. The events of a reply come in this order. `COMMODITY_PURCHASED` is
/// declared, but no client code sends it.
pub(crate) fn confirm_purchase(state: &mut LuaState) -> LuaResult<u32> {
    let (item_id, quantity) = read_purchase(state)?;
    let Some(reply) = commit_purchase(state, item_id, quantity)? else {
        return Ok(0);
    };
    dispatch_event_now(state, "AUCTION_HOUSE_THROTTLED_MESSAGE_SENT", &[])?;
    // INFERRED: the item is in the bags before the reply.
    if let PurchaseReply::Bought(bags) = &reply {
        super::new_items::publish_bag_receipts(state, bags.clone())?;
    }
    dispatch_event_now(
        state,
        "AUCTION_HOUSE_THROTTLED_MESSAGE_RESPONSE_RECEIVED",
        &[],
    )?;
    match reply {
        PurchaseReply::Bought(_) => publish_success(state, item_id, quantity)?,
        PurchaseReply::NoRoom => dispatch_inventory_full(state)?,
        PurchaseReply::Failed => dispatch_event_now(state, "COMMODITY_PURCHASE_FAILED", &[])?,
    }
    Ok(0)
}

/// The client sends the notification when it has the name of the item.
fn publish_success(state: &mut LuaState, item_id: i32, quantity: i32) -> LuaResult<()> {
    dispatch_event_now(state, "COMMODITY_PURCHASE_SUCCEEDED", &[])?;
    let name = {
        let sim = borrow_state(state)?;
        sim.item_info(item_id as u32)
            .map(|item| item.name.to_string())
    };
    let Some(name) = name else {
        return Ok(());
    };
    let name = create_string(state, &name);
    dispatch_event_now(
        state,
        "AUCTION_HOUSE_SHOW_COMMODITY_WON_NOTIFICATION",
        &[name, Val::Num(f64::from(quantity))],
    )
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

/// Pays and stores the purchase; none without a matching quote. The quote stays when the bags
/// have no room.
fn commit_purchase(
    state: &LuaState,
    item_id: i32,
    quantity: i32,
) -> LuaResult<Option<PurchaseReply>> {
    let mut sim = borrow_state_mut(state)?;
    let Some(total) = quoted_total(&sim, item_id, quantity) else {
        return Ok(None);
    };
    let listed = sim
        .auction_commodity_searches
        .get(&item_id)
        .and_then(|bucket| quote_total(&bucket.entries, quantity));
    if sim.player.money < total || listed != Some(total) {
        sim.commodity_purchase_quote = None;
        return Ok(Some(PurchaseReply::Failed));
    }
    let Some(placement) = plan_placement(&sim, CARRIED_BAG_IDS, item_id as u32, quantity) else {
        return Ok(Some(PurchaseReply::NoRoom));
    };
    sim.commodity_purchase_quote = None;
    if let Some(bucket) = sim.auction_commodity_searches.get_mut(&item_id) {
        drain_listings(&mut bucket.entries, quantity);
    }
    sim.player.money -= total;
    let slots = placement.store(&mut sim);
    let bags = slots.into_iter().map(|(bag, _)| bag).collect();
    Ok(Some(PurchaseReply::Bought(bags)))
}

/// The price of the unexpired quote for exactly this purchase.
fn quoted_total(sim: &SimState, item_id: i32, quantity: i32) -> Option<i64> {
    let quote = sim.commodity_purchase_quote.as_ref()?;
    let is_open = quote.expires_at > sim.clock_elapsed().as_secs_f64();
    (is_open && quote.item_id == item_id && quote.quantity == quantity).then_some(quote.total_price)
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
