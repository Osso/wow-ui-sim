//! The one owner of the events that follow a change of the owned items.
//! See `docs/specs/owned-item-events.md`.
//!
//! The senders of the bag events call it after they changed the state. It compares the items with
//! those of the last call, so no caller names the items that it changed.

use crate::c_api::c_action_bar_counts::refresh_item_slots;
use crate::c_api::cursor_return::extracted_item;
use crate::c_api::item_count::{is_carried_container, is_carried_inventory_slot, worn_items};
use crate::client_profile::ACTIVE;
use crate::lua_api::SimState;
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::borrow_state_mut;
use crate::lua_api::state::CursorItemOrigin;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};
use std::collections::{BTreeMap, BTreeSet};

/// What the player owns of one item.
#[derive(Debug, Default, PartialEq, Eq)]
struct ItemStock {
    /// All pieces: carried, worn, in a bank, in an open trade offer, in the sell slot of the auction
    /// house, or taken from there by the cursor.
    owned: i64,
    /// The sorted sizes of the carried and worn stacks. A move keeps them; a split does not.
    carried: Vec<i32>,
}

type Stock = BTreeMap<u32, ItemStock>;

#[derive(Debug, Default)]
pub struct StockWatch {
    announced: Stock,
    /// Items whose `ITEM_COUNT_CHANGED` waits for the end of the change.
    count_events: BTreeSet<u32>,
}

fn current_stock(sim: &SimState) -> Stock {
    let mut stock = Stock::new();
    let mut add = |item_id: u32, count: i32, is_carried: bool| {
        let item = stock.entry(item_id).or_default();
        item.owned += i64::from(count);
        if is_carried {
            item.carried.push(count);
        }
    };
    for (&(bag, _), stack) in &sim.bag_items {
        add(stack.item_id, stack.stack_count, is_carried_container(bag));
    }
    for (slot, item_id) in worn_items(sim) {
        add(item_id, 1, is_carried_inventory_slot(sim, slot));
    }
    let offers = sim.active_trade.iter().flat_map(|trade| &trade.bag_offers);
    let offered = offers.flatten().map(|offer| offer.item.clone());
    let detached = extracted_item(sim)
        .filter(|(origin, _)| !matches!(origin, CursorItemOrigin::GuildBank { .. }))
        .map(|(_, item)| item);
    for item in offered.chain(sim.auction_sell_item.clone()).chain(detached) {
        add(item.item_id, item.stack_count, false);
    }
    for item in stock.values_mut() {
        item.carried.sort_unstable();
    }
    stock
}

/// Take the present items as known, without events: at the start and at login.
pub(crate) fn accept_stock(sim: &mut SimState) {
    sim.stock_watch = StockWatch {
        announced: current_stock(sim),
        count_events: BTreeSet::new(),
    };
}

/// The items whose carried stacks changed since the last call.
fn take_changed_items(sim: &mut SimState) -> BTreeSet<u32> {
    let current = current_stock(sim);
    let watch = &mut sim.stock_watch;
    let absent = ItemStock::default();
    let mut changed = BTreeSet::new();
    for &item_id in watch.announced.keys().chain(current.keys()) {
        let old = watch.announced.get(&item_id).unwrap_or(&absent);
        let new = current.get(&item_id).unwrap_or(&absent);
        if old.owned != new.owned {
            watch.count_events.insert(item_id);
        }
        if old.carried != new.carried {
            changed.insert(item_id);
        }
    }
    watch.announced = current;
    changed
}

/// Read the action slots of the changed items again. VERIFIED on Retail and Mists (clean room
/// answer 308, E): this comes before `BAG_UPDATE`.
pub(crate) fn refresh_changed_slots(state: &mut LuaState) -> LuaResult<()> {
    let changed = take_changed_items(&mut *borrow_state_mut(state)?);
    refresh_item_slots(state, &changed)
}

/// End a change without a bag, as of a worn item.
pub(crate) fn publish_owned_counts(state: &mut LuaState) -> LuaResult<()> {
    refresh_changed_slots(state)?;
    let items = std::mem::take(&mut borrow_state_mut(state)?.stock_watch.count_events);
    // VERIFIED (answer 308, E): Mists does not send it. INFERRED: PTR and Forever do as Retail, the
    // other clients as Mists.
    if !ACTIVE.shares_retail_12_api() {
        return Ok(());
    }
    for item_id in items {
        dispatch_event_now(state, "ITEM_COUNT_CHANGED", &[Val::Num(f64::from(item_id))])?;
    }
    Ok(())
}

/// End a change of bags. VERIFIED on Retail (answer 309): `ITEM_COUNT_CHANGED` comes after
/// `BAG_UPDATE_DELAYED`.
pub(crate) fn publish_bag_update_delayed(state: &mut LuaState) -> LuaResult<()> {
    refresh_changed_slots(state)?;
    dispatch_event_now(state, "BAG_UPDATE_DELAYED", &[])?;
    publish_owned_counts(state)
}
