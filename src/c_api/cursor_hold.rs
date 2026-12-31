//! The item that the cursor holds, and its move to another slot.
//!
//! VERIFIED (clean room 172, Retail and Mists): a pickup leaves the item in its slot and
//! locks it there; the cursor only refers to it. The lock is derived from the cursor. A split
//! is a held count below the count of the stack in the slot.
//!
//! A payload that is in no slot (a guild bank withdrawal, an item taken out of a trade or an
//! auction) is detached: the cursor has its data. `cursor_return` gives it back.

use crate::c_api::item_location::ItemSlot;
use crate::c_api::item_spell::cursor_slot_compatibility::{bag_fits_container, is_item_compatible};
use crate::c_api::item_spell::item_bound::keep_bound;
use crate::c_api::item_spell::item_equip::{
    dispatch_lock_transition, forget_stack, is_locked_at, is_selected_for_mail, split_part_identity,
};
use crate::c_api::item_spell::{ChangedSlots, item_id_is_keystone, publish_changes};
use crate::c_api::{classic_bag_slots, container_inventory, item_upgrade_eligibility};
use crate::lua_api::globals::missing_surface::professions::primary_profession_skill_lines;
use crate::lua_api::globals::real::cursor_model;
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::{borrow_state, borrow_state_mut, create_string};
use crate::lua_api::state::classic_bag_layout::{self, BANK_CONTAINER};
use crate::lua_api::state::{CursorInfo, CursorItemOrigin, SimState};
use rilua::LuaResult;
use rilua::vm::state::LuaState;
use sim_inventory::BagItem;

type Primaries = [Option<i32>; 2];

/// The slot of the held item, if the item is still in it. An item that waits for an equip
/// answer is staged: it has its own lock.
pub(crate) fn held_slot(sim: &SimState) -> Option<ItemSlot> {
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
pub(crate) fn locks(sim: &SimState, slot: ItemSlot) -> bool {
    held_slot(sim) == Some(slot) || sim.cursor_storage.moving.contains(&slot)
}

/// The held item with the held count. `None` for a merchant offer, for a staged item and for
/// an item that is no longer in its slot.
pub(crate) fn held_item(sim: &SimState) -> Option<BagItem> {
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
pub(crate) fn is_split(sim: &SimState) -> bool {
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

fn slot_item(sim: &SimState, slot: ItemSlot) -> Option<BagItem> {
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
pub(crate) fn pick_up(state: &mut LuaState, slot: ItemSlot, count: Option<i32>) -> LuaResult<()> {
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
pub(crate) fn hold(state: &mut LuaState, slot: ItemSlot, count: Option<i32>) -> LuaResult<()> {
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
pub(crate) fn take_held_item(sim: &mut SimState) -> Option<(BagItem, Option<ItemSlot>)> {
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
pub(crate) fn hand_over_held_item(sim: &mut SimState) -> Option<(BagItem, Option<ItemSlot>)> {
    if sim.keystone.cursor_location.is_some() {
        return None;
    }
    take_held_item(sim)
}

/// A detached item left no slot, but the player can own one item less.
pub(crate) fn publish_source(state: &mut LuaState, source: Option<ItemSlot>) -> LuaResult<()> {
    match source {
        Some(slot) => publish_slots(state, &[(slot, true)]),
        None => super::owned_stock::publish_owned_counts(state),
    }
}

/// `None`: the slot has no such item, or it has a bag with contents.
pub(crate) fn take_from_slot(sim: &mut SimState, slot: ItemSlot, count: i32) -> Option<BagItem> {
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

fn take_whole_slot(sim: &mut SimState, slot: ItemSlot) -> Option<BagItem> {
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

fn store_in_slot(sim: &mut SimState, slot: ItemSlot, item: BagItem) {
    match slot {
        ItemSlot::Bag(bag, index) => {
            sim.inventory_mut().insert_new_bag_item((bag, index), item);
        }
        ItemSlot::Equipment(index) => match classic_bag_slots::bag_of_slot(sim, index) {
            Some(bag) => classic_bag_slots::equip_bag(sim, bag, item),
            None => container_inventory::equip_payload(sim, index, item),
        },
    }
}

/// Drop the held item in the first free slot of a bag; its own slot is free too.
pub(crate) fn drop_in_bag(state: &mut LuaState, bag: i32) -> LuaResult<bool> {
    let free = {
        let sim = borrow_state(state)?;
        let own = held_slot(&sim).filter(|_| !is_split(&sim));
        (1..=sim.inventory().bag_num_slots(bag))
            .map(|index| ItemSlot::Bag(bag, index))
            .find(|&slot| slot.item_id(&sim).is_none() || own == Some(slot))
    };
    let Some(slot) = free else {
        return Ok(false);
    };
    drop_on(state, slot)?;
    Ok(true)
}

/// Drop the held item on a slot.
///
/// VERIFIED (clean room 172): the own source cancels the pickup before each other test. A
/// locked target keeps the cursor, but a split stack skips this test in a bag (clean room 270,
/// Retail). Else the client locks an occupied target (not for a split),
/// clears the cursor and leaves the source locked for the server. The displaced item never goes
/// on the cursor.
///
/// Simulator policy: the server answers at once, after the cursor events. Its event order
/// (unlocks, then inventory changes) is UNKNOWN on the clients.
pub(crate) fn drop_on(state: &mut LuaState, target: ItemSlot) -> LuaResult<()> {
    let source = held_slot(&*borrow_state(state)?);
    if source == Some(target) {
        return cursor_model::clear_and_announce(state);
    }
    if !can_drop(&*borrow_state(state)?, target) {
        return Ok(());
    }
    match source {
        Some(source) => submit_move(state, source, target),
        None => store_detached(state, target),
    }
}

/// INFERRED apart from the lock test: a letter keeps an item that it just took over, the
/// keyring takes keys, a bag slot takes a bag and keeps a bag with contents, and an equipment
/// slot takes no stack and no keystone. A refusal keeps the cursor.
fn can_drop(sim: &SimState, target: ItemSlot) -> bool {
    let Some(item) = held_item(sim) else {
        return false;
    };
    let in_letter = held_slot(sim).is_some_and(|source| is_selected_for_mail(sim, source));
    let to_bag = matches!(target, ItemSlot::Bag(..));
    if in_letter || (is_locked_at(sim, target) && !(to_bag && is_split(sim))) {
        return false;
    }
    if to_bag {
        return accepts(sim, target, item.item_id);
    }
    item.stack_count == 1 && accepts(sim, target, item.item_id) && is_free_to_leave(sim, target)
}

fn accepts(sim: &SimState, slot: ItemSlot, item_id: u32) -> bool {
    match slot {
        ItemSlot::Bag(bag, _) => classic_bag_slots::accepts_item(sim, bag, item_id),
        ItemSlot::Equipment(index) => match classic_bag_slots::bag_of_slot(sim, index) {
            Some(bag) => classic_bag_slots::is_bag(item_id) && bag_fits_container(item_id, bag),
            None => !item_id_is_keystone(sim, item_id),
        },
    }
}

struct Move {
    source: ItemSlot,
    target: ItemSlot,
    count: i32,
    /// The whole stack moves, not a split part.
    whole: bool,
}

fn submit_move(state: &mut LuaState, source: ItemSlot, target: ItemSlot) -> LuaResult<()> {
    let (submitted, locks_target) = {
        let mut sim = borrow_state_mut(state)?;
        let Some(held) = held_item(&sim) else {
            return Ok(());
        };
        let submitted = Move {
            source,
            target,
            count: held.stack_count,
            whole: !is_split(&sim),
        };
        let locks_target = submitted.whole && target.item_id(&sim).is_some();
        sim.cursor_storage.moving.push(source);
        if locks_target {
            sim.cursor_storage.moving.push(target);
        }
        (submitted, locks_target)
    };
    if locks_target {
        dispatch_lock_transition(state, target, true)?;
    }
    cursor_model::clear_and_announce(state)?;
    settle_move(state, &submitted)
}

fn settle_move(state: &mut LuaState, submitted: &Move) -> LuaResult<()> {
    let slots = [submitted.source, submitted.target];
    let primaries = primary_profession_skill_lines(state);
    let (moved, unlocked, had_items) = {
        let mut sim = borrow_state_mut(state)?;
        let had_items = slots.map(|slot| slot.item_id(&sim).is_some());
        let moved = apply_move(&mut sim, submitted, primaries);
        sim.cursor_storage.moving.clear();
        // A split part was never locked. Each other item unlocks where it is now.
        let locked = &slots[..if submitted.whole { 2 } else { 1 }];
        let unlocked: Vec<_> = locked
            .iter()
            .copied()
            .filter(|slot| slot.item_id(&sim).is_some() && !is_locked_at(&sim, *slot))
            .collect();
        (moved, unlocked, had_items)
    };
    for slot in unlocked {
        dispatch_lock_transition(state, slot, false)?;
    }
    if moved {
        publish_slots(state, &[(slots[0], had_items[0]), (slots[1], had_items[1])])?;
    }
    Ok(())
}

/// INFERRED server result: move, merge up to the stack limit, or exchange. A merge remainder
/// stays in the source. `false`: refused, nothing changes.
fn apply_move(sim: &mut SimState, submitted: &Move, primaries: Primaries) -> bool {
    let &Move { source, target, .. } = submitted;
    if is_inside(sim, source, target) || !is_free_to_leave(sim, source) {
        return false;
    }
    let Some(stack) = slot_item(sim, source) else {
        return false;
    };
    let Some(occupant) = slot_item(sim, target) else {
        return transfer(sim, submitted);
    };
    let room = container_inventory::matching_stack_room(sim, &stack, &occupant).unwrap_or(0);
    if room > 0 {
        return merge(sim, source, target, submitted.count.min(room));
    }
    submitted.whole && exchange(sim, source, target, primaries)
}

/// A bag does not go into itself.
fn is_inside(sim: &SimState, source: ItemSlot, target: ItemSlot) -> bool {
    let (ItemSlot::Equipment(index), ItemSlot::Bag(bag, _)) = (source, target) else {
        return false;
    };
    classic_bag_slots::bag_of_slot(sim, index) == Some(bag)
}

fn transfer(sim: &mut SimState, submitted: &Move) -> bool {
    let &Move { source, target, .. } = submitted;
    let item = if submitted.whole {
        item_upgrade_eligibility::swap_locations(sim, source, target);
        take_whole_slot(sim, source)
    } else {
        take_from_slot(sim, source, submitted.count)
    };
    let moved = item.is_some();
    if let Some(item) = item {
        store_in_slot(sim, target, item);
    }
    moved
}

fn merge(sim: &mut SimState, source: ItemSlot, target: ItemSlot, count: i32) -> bool {
    let ItemSlot::Bag(bag, index) = target else {
        return false;
    };
    let Some(taken) = take_from_slot(sim, source, count) else {
        return false;
    };
    forget_stack(sim, taken.owned_identity);
    if let Some(stack) = sim.bag_items.get_mut(&(bag, index)) {
        stack.stack_count += count;
    }
    true
}

fn exchange(sim: &mut SimState, source: ItemSlot, target: ItemSlot, primaries: Primaries) -> bool {
    let fits = target
        .item_id(sim)
        .is_some_and(|item_id| takes_back(sim, source, item_id, primaries));
    if !fits || !is_free_to_leave(sim, target) {
        return false;
    }
    item_upgrade_eligibility::swap_locations(sim, source, target);
    let (Some(held), Some(displaced)) =
        (take_whole_slot(sim, source), take_whole_slot(sim, target))
    else {
        return false;
    };
    store_in_slot(sim, target, held);
    store_in_slot(sim, source, displaced);
    true
}

/// The displaced item goes into the source slot, so that slot must be able to hold it.
fn takes_back(sim: &SimState, source: ItemSlot, item_id: u32, primaries: Primaries) -> bool {
    let worn = match source {
        ItemSlot::Equipment(index) if classic_bag_slots::bag_of_slot(sim, index).is_none() => index,
        _ => return accepts(sim, source, item_id),
    };
    u32::try_from(worn - 1).is_ok_and(|slot| is_item_compatible(sim, item_id, slot, primaries))
}

fn is_free_to_leave(sim: &SimState, slot: ItemSlot) -> bool {
    let ItemSlot::Equipment(index) = slot else {
        return true;
    };
    classic_bag_slots::bag_of_slot(sim, index)
        .is_none_or(|bag| classic_bag_slots::is_empty_bag(sim, bag))
}

/// A detached payload has no slot to exchange with: it fills an empty slot or a matching
/// stack. What does not fit stays on the cursor.
fn store_detached(state: &mut LuaState, target: ItemSlot) -> LuaResult<()> {
    let had_item = target.item_id(&*borrow_state(state)?).is_some();
    let stored = fill_from_cursor(&mut *borrow_state_mut(state)?, target);
    let Some(rest) = stored else {
        return Ok(());
    };
    if rest == 0 {
        cursor_model::clear_and_announce(state)?;
    }
    publish_slots(state, &[(target, had_item)])
}

/// The count that stays on the cursor. `None`: the slot takes nothing.
fn fill_from_cursor(sim: &mut SimState, target: ItemSlot) -> Option<i32> {
    let held = held_item(sim)?;
    let Some(occupant) = slot_item(sim, target) else {
        store_in_slot(sim, target, held);
        return Some(0);
    };
    let room = container_inventory::matching_stack_room(sim, &held, &occupant)?;
    let moved = held.stack_count.min(room);
    let ItemSlot::Bag(bag, index) = target else {
        return None;
    };
    if moved <= 0 {
        return None;
    }
    sim.bag_items.get_mut(&(bag, index))?.stack_count += moved;
    let rest = held.stack_count - moved;
    if let Some(CursorInfo::Item { stack_count, .. }) = &mut sim.cursor_item {
        *stack_count = rest;
    }
    if rest == 0 {
        forget_stack(sim, held.owned_identity);
    }
    Some(rest)
}

/// Announce changed slots; each slot comes with whether it had an item before.
fn publish_slots(state: &mut LuaState, slots: &[(ItemSlot, bool)]) -> LuaResult<()> {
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
