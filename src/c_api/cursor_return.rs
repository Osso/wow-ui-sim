//! Return of the held item or copper before the cursor is cleared or replaced.
//!
//! INFERRED on every client: a drag only reserves the item or the copper, so a
//! cancel cannot lose it. Only an item that left its slot has bag details. A staged
//! item, a merchant row or a catalog item is still in its place.

use crate::c_api::container_inventory::{self, read_cursor_bag_item};
use crate::c_api::{classic_bag_slots, item_upgrade_eligibility};
use crate::lua_api::globals::real::cursor_model;
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::globals::trade_verbs::rejoin_split_stack;
use crate::lua_api::methods::borrow_state_mut;
use crate::lua_api::state::{CursorInfo, CursorItemOrigin, SimState};
use rilua::LuaResult;
use rilua::vm::state::LuaState;
use sim_inventory::BagItem;

/// The place that got the held payload back.
#[derive(Clone, Copy)]
enum Returned {
    Nothing,
    Money,
    Item(CursorItemOrigin),
}

/// The held item and its source, if the item left that source.
pub(crate) fn extracted_item(sim: &SimState) -> Option<(CursorItemOrigin, BagItem)> {
    let details = sim.cursor_storage.bag_details.as_ref()?;
    let Some(CursorInfo::Item { origin, .. }) = &sim.cursor_item else {
        return None;
    };
    (details.origin == *origin).then_some((*origin, read_cursor_bag_item(sim)?))
}

/// Whether the cursor can give up its payload without a loss.
pub(crate) fn can_return(sim: &SimState) -> bool {
    extracted_item(sim).is_none_or(|(origin, item)| source_has_room(sim, origin, &item))
}

fn source_has_room(sim: &SimState, origin: CursorItemOrigin, item: &BagItem) -> bool {
    let fits = |rest: Option<&BagItem>| {
        rest.is_none_or(|rest| rejoin_split_stack(sim, rest, item).is_some())
    };
    match origin {
        CursorItemOrigin::Bag { bag, slot } => fits(sim.bag_items.get(&(bag, slot))),
        CursorItemOrigin::GuildBank { tab, slot } => fits(sim.guild_bank_items.get(&(tab, slot))),
        CursorItemOrigin::Equipped { slot } => match classic_bag_slots::bag_of_slot(sim, slot) {
            Some(bag) => classic_bag_slots::is_empty_bag_slot(sim, bag),
            None => !sim.player.equipped_items.contains_key(&slot),
        },
        CursorItemOrigin::Merchant { .. } | CursorItemOrigin::Unknown => false,
    }
}

/// Settle the payload in its source. The caller clears or replaces the cursor.
/// `None` changes nothing: another item has the place.
fn return_payload(sim: &mut SimState) -> Option<Returned> {
    if !can_return(sim) {
        return None;
    }
    let returned = if let Some((origin, item)) = extracted_item(sim) {
        return_item(sim, origin, item);
        Returned::Item(origin)
    } else if return_copper(sim) {
        Returned::Money
    } else {
        Returned::Nothing
    };
    item_upgrade_eligibility::discard_cursor(sim);
    Some(returned)
}

/// Put held copper in the wallet. The caller clears or replaces the cursor.
fn return_copper(sim: &mut SimState) -> bool {
    let Some(CursorInfo::Money { copper }) = sim.cursor_item else {
        return false;
    };
    sim.player.money += copper as i64;
    true
}

fn return_item(sim: &mut SimState, origin: CursorItemOrigin, item: BagItem) {
    match origin {
        CursorItemOrigin::Bag { bag, slot } => return_to_bag(sim, (bag, slot), item),
        CursorItemOrigin::GuildBank { tab, slot } => return_to_guild_bank(sim, (tab, slot), item),
        CursorItemOrigin::Equipped { slot } => match classic_bag_slots::bag_of_slot(sim, slot) {
            Some(bag) => classic_bag_slots::equip_bag(sim, bag, item),
            None => {
                container_inventory::swap_equipped_item_from_cursor(sim, slot, false);
            }
        },
        CursorItemOrigin::Merchant { .. } | CursorItemOrigin::Unknown => {}
    }
}

fn return_to_bag(sim: &mut SimState, source: (i32, i32), item: BagItem) {
    let rest = sim.bag_items.get(&source);
    if let Some(stack) = rest.and_then(|rest| rejoin_split_stack(sim, rest, &item)) {
        sim.bag_items.insert(source, stack);
    } else {
        container_inventory::swap_bag_slot_and_cursor(sim, source.0, source.1);
    }
}

/// A canceled withdrawal gives its daily allowance back.
fn return_to_guild_bank(sim: &mut SimState, source: (i32, i32), item: BagItem) {
    let rest = sim.guild_bank_items.get(&source);
    let stack = rest
        .and_then(|rest| rejoin_split_stack(sim, rest, &item))
        .unwrap_or(item);
    sim.guild_bank_items.insert(source, stack);
    let tab = usize::try_from(source.0 - 1)
        .ok()
        .and_then(|index| sim.guild_bank_tabs.get_mut(index));
    if let Some(tab) = tab.filter(|tab| tab.remaining_withdrawals >= 0) {
        tab.remaining_withdrawals += 1;
    }
}

fn publish(state: &mut LuaState, returned: Returned) -> LuaResult<()> {
    match returned {
        Returned::Nothing => Ok(()),
        Returned::Money => dispatch_event_now(state, "PLAYER_MONEY", &[]),
        Returned::Item(CursorItemOrigin::Bag { bag, slot }) => {
            classic_bag_slots::publish_slot_change(state, bag, slot)
        }
        Returned::Item(CursorItemOrigin::Equipped { slot }) => {
            if !classic_bag_slots::publish_returned_bag(state, slot)? {
                container_inventory::publish_inventory_alerts(state)?;
            }
            Ok(())
        }
        Returned::Item(_) => dispatch_event_now(state, "GUILDBANKBAGSLOTS_CHANGED", &[]),
    }
}

/// `ClearCursor` for a reload: it changes the model only, because the UI is torn down.
/// INFERRED (answer 183): the native teardown makes the `ClearCursor` call.
pub(crate) fn clear_for_reload(sim: &mut SimState) {
    if return_payload(sim).is_some() {
        cursor_model::clear_model(sim);
    }
}

/// Return held copper, let `change` replace the cursor, then announce the return.
/// The source of `change` already stored a held item, so only copper can be lost.
pub(crate) fn return_copper_then(
    state: &mut LuaState,
    change: impl FnOnce(&mut LuaState) -> LuaResult<()>,
) -> LuaResult<()> {
    let returned = return_copper(&mut *borrow_state_mut(state)?);
    change(state)?;
    if returned {
        publish(state, Returned::Money)?;
    }
    Ok(())
}

/// Return the payload, let `change` clear or replace the cursor, then announce the
/// return. `false`: the source is taken, so the cursor keeps its payload.
pub(crate) fn return_then(
    state: &mut LuaState,
    change: impl FnOnce(&mut LuaState) -> LuaResult<()>,
) -> LuaResult<bool> {
    let returned = return_payload(&mut *borrow_state_mut(state)?);
    let Some(returned) = returned else {
        return Ok(false);
    };
    change(state)?;
    publish(state, returned)?;
    Ok(true)
}
