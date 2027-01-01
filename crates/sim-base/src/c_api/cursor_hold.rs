//! The item that the cursor holds, and its move to another slot.
//!
//! VERIFIED (clean room 172, Retail and Mists): a pickup leaves the item in its slot and
//! locks it there; the cursor only refers to it. The lock is derived from the cursor. A split
//! is a held count below the count of the stack in the slot.
//!
//! A payload that is in no slot (a guild bank withdrawal, an item taken out of a trade or an
//! auction) is detached: the cursor has its data. `cursor_return` gives it back.

use crate::c_api::item_location::ItemSlot;
use crate::c_api::item_spell::ChangedSlots;
use crate::c_api::item_spell::item_bound::keep_bound;
use crate::c_api::item_spell::item_equip::dispatch_lock_transition;
use crate::c_api::item_spell::item_equip::is_locked_at;
use crate::c_api::item_spell::item_equip::is_selected_for_mail;
use crate::c_api::item_spell::item_equip::split_part_identity;
use crate::c_api::item_spell::publish_changes;
use crate::c_api::{classic_bag_slots, container_inventory, item_upgrade_eligibility};
use crate::lua_api::globals::real::cursor_model;
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::borrow_state;
use crate::lua_api::methods::create_string;
use crate::lua_api::state::classic_bag_layout::{self, BANK_CONTAINER};
use crate::lua_api::state::{CursorInfo, CursorItemOrigin, SimState};
use rilua::LuaResult;
use rilua::vm::state::LuaState;
use sim_inventory::BagItem;

/// The slot of the held item, if the item is still in it. An item that waits for an equip
/// answer is staged: it has its own lock.
pub fn held_slot(sim: &SimState) -> Option<ItemSlot> {
    if sim.item_equip.staged.is_some() || sim.cursor_storage.bag_details.is_some() {
        return None;
    }
    let CursorInfo::Item {
        item_id, origin, ..
    } = sim.cursor_item.as_ref()?
    else {
        return None;
    };
    let slot = match *origin {
        CursorItemOrigin::Bag { bag, slot } => ItemSlot::Bag(bag, slot),
        CursorItemOrigin::Equipped { slot } => ItemSlot::Equipment(slot),
        _ => return None,
    };
    (slot.item_id(sim) == Some(*item_id)).then_some(slot)
}

/// The lock that the cursor puts on a slot: the held item, or a move in progress.
pub fn locks(sim: &SimState, slot: ItemSlot) -> bool {
    held_slot(sim) == Some(slot) || sim.cursor_storage.moving.contains(&slot)
}

/// The held item with the held count. `None` for a merchant offer, for a staged item and for
/// an item that is no longer in its slot.
pub fn held_item(sim: &SimState) -> Option<BagItem> {
    if sim.item_equip.staged.is_some() {
        return None;
    }
    let CursorInfo::Item {
        item_id,
        stack_count,
        applied_transmog,
        owned_identity,
        origin,
    } = sim.cursor_item.as_ref()?
    else {
        return None;
    };
    if matches!(origin, CursorItemOrigin::Merchant { .. }) {
        return None;
    }
    if let Some(slot) = held_slot(sim) {
        return part_of(slot_item(sim, slot)?, *stack_count);
    }
    let details = sim.cursor_storage.bag_details.as_ref();
    let has_slot = matches!(
        origin,
        CursorItemOrigin::Bag { .. } | CursorItemOrigin::Equipped { .. }
    );
    if has_slot && details.is_none() {
        return None;
    }
    Some(BagItem {
        item_id: *item_id,
        stack_count: *stack_count,
        hyperlink: details.and_then(|details| details.hyperlink.clone()),
        durability: details.and_then(|details| details.durability),
        applied_transmog: *applied_transmog,
        owned_identity: *owned_identity,
    })
}

/// The cursor holds a part of the stack in its slot.
pub fn is_split(sim: &SimState) -> bool {
    let rest = held_slot(sim).and_then(|slot| {
        let stack = slot_item(sim, slot)?.stack_count;
        Some(stack - held_item(sim)?.stack_count)
    });
    rest.is_some_and(|rest| rest > 0)
}

/// The part on the cursor has no identity; `take_from_slot` gives it one for used charges.
fn part_of(stack: BagItem, count: i32) -> Option<BagItem> {
    if count >= stack.stack_count {
        return Some(stack);
    }
    (count > 0).then_some(BagItem {
        stack_count: count,
        owned_identity: None,
        ..stack
    })
}

pub fn slot_item(sim: &SimState, slot: ItemSlot) -> Option<BagItem> {
    match slot {
        ItemSlot::Bag(bag, index) => sim.bag_items.get(&(bag, index)).cloned(),
        ItemSlot::Equipment(index) => match classic_bag_slots::bag_of_slot(sim, index) {
            Some(bag) => classic_bag_slots::slot_bag_item(sim, bag),
            None => {
                let item = sim.player.equipped_items.get(&index)?.clone();
                let durability = sim.equipped_item_durability.get(&index).copied();
                Some(container_inventory::equipped_cursor_payload(
                    item, durability,
                ))
            }
        },
    }
}

/// Hold `count` items of a slot. A locked slot gives nothing and reports no error.
pub fn pick_up(state: &mut LuaState, slot: ItemSlot, count: Option<i32>) -> LuaResult<()> {
    if is_locked_at(&*borrow_state(state)?, slot) {
        return Ok(());
    }
    hold(state, slot, count)?;
    let held = held_slot(&*borrow_state(state)?) == Some(slot);
    if held {
        dispatch_lock_transition(state, slot, true)?;
    }
    Ok(())
}

/// Put the item of a slot on the cursor. The caller owns the lock events.
pub fn hold(state: &mut LuaState, slot: ItemSlot, count: Option<i32>) -> LuaResult<()> {
    let item = {
        let sim = borrow_state(state)?;
        slot_item(&sim, slot).and_then(|item| {
            let count = count.unwrap_or(item.stack_count);
            part_of(item, count)
        })
    };
    let Some(item) = item else {
        return Ok(());
    };
    let cursor = CursorInfo::Item {
        owned_identity: item.owned_identity,
        item_id: item.item_id,
        stack_count: item.stack_count,
        origin: slot.cursor_origin(),
        applied_transmog: item.applied_transmog,
    };
    cursor_model::place(state, cursor)?;
    cursor_model::legacy_changed(state);
    Ok(())
}

/// Take the held items away from the player. The caller clears the cursor, then announces
/// the source with `publish_source`. INFERRED: a letter keeps an item that it just took over.
pub fn take_held_item(sim: &mut SimState) -> Option<(BagItem, Option<ItemSlot>)> {
    let item = held_item(sim)?;
    let source = held_slot(sim);
    if source.is_some_and(|slot| is_selected_for_mail(sim, slot)) {
        return None;
    }
    if let Some(slot) = source {
        take_from_slot(sim, slot, item.stack_count)?;
    }
    Some((item, source))
}

/// Take the held items for a trade, an auction or a guild bank. INFERRED: these refuse a
/// keystone that left the receptacle.
pub fn hand_over_held_item(sim: &mut SimState) -> Option<(BagItem, Option<ItemSlot>)> {
    if sim.keystone.cursor_location.is_some() {
        return None;
    }
    take_held_item(sim)
}

/// A detached item left no slot, but the player can own one item less.
pub fn publish_source(state: &mut LuaState, source: Option<ItemSlot>) -> LuaResult<()> {
    match source {
        Some(slot) => publish_slots(state, &[(slot, true)]),
        None => super::owned_stock::publish_owned_counts(state),
    }
}

/// `None`: the slot has no such item, or it has a bag with contents.
pub fn take_from_slot(sim: &mut SimState, slot: ItemSlot, count: i32) -> Option<BagItem> {
    if let ItemSlot::Bag(bag, index) = slot {
        let stack = sim.bag_items.get_mut(&(bag, index))?;
        if count < stack.stack_count {
            let mut part = part_of(stack.clone(), count)?;
            stack.stack_count -= count;
            let source = stack.owned_identity;
            part.owned_identity = split_part_identity(sim, source);
            return Some(part);
        }
    }
    let item = take_whole_slot(sim, slot)?;
    item_upgrade_eligibility::discard_location(sim, slot);
    Some(item)
}

pub fn take_whole_slot(sim: &mut SimState, slot: ItemSlot) -> Option<BagItem> {
    if let ItemSlot::Equipment(index) = slot {
        keep_bound(sim, index);
    }
    match slot {
        ItemSlot::Bag(bag, index) => sim.inventory_mut().remove_bag_item((bag, index)),
        ItemSlot::Equipment(index) => match classic_bag_slots::bag_of_slot(sim, index) {
            Some(bag) => classic_bag_slots::take_bag(sim, bag),
            None => {
                let item = sim.player.equipped_items.remove(&index)?;
                let durability = sim.equipped_item_durability.remove(&index);
                Some(container_inventory::equipped_cursor_payload(
                    item, durability,
                ))
            }
        },
    }
}

/// Announce changed slots; each slot comes with whether it had an item before.
pub fn publish_slots(state: &mut LuaState, slots: &[(ItemSlot, bool)]) -> LuaResult<()> {
    let mut changes = ChangedSlots::default();
    for &(slot, had_item) in slots {
        match slot {
            ItemSlot::Bag(BANK_CONTAINER, index) if classic_bag_layout::layout().is_some() => {
                classic_bag_slots::publish_slot_change(state, BANK_CONTAINER, index)?;
            }
            ItemSlot::Bag(bag, _) => {
                changes.bags.insert(bag);
            }
            ItemSlot::Equipment(index) => {
                let bag = classic_bag_slots::bag_of_slot(&*borrow_state(state)?, index);
                match bag {
                    Some(bag) => classic_bag_slots::publish_bag_slot(state, bag, had_item)?,
                    None => {
                        changes.equipment.insert(index);
                    }
                }
            }
        }
    }
    let worn_changed = !changes.equipment.is_empty();
    publish_changes(state, changes)?;
    if worn_changed {
        let unit = create_string(state, "player");
        dispatch_event_now(state, "UNIT_INVENTORY_CHANGED", &[unit])?;
        container_inventory::publish_inventory_alerts(state)?;
    }
    Ok(())
}
