//! Retail equips saved owned instances instead of recreating catalog items.

use super::{EquipmentSet, finish_set, saved_location};
use crate::c_api::container_inventory::equipped_cursor_payload;
use crate::c_api::item_location::ItemSlot;
use crate::c_api::item_spell::item_bound::keep_bound;
use crate::c_api::owned_stock::refresh_changed_slots;
use crate::c_api::{item_upgrade_eligibility, new_items};
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::borrow_state_mut;
use crate::lua_api::state::SimState;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};
use sim_inventory::BagItem;
use std::collections::BTreeSet;

#[derive(Default)]
pub(crate) struct ChangedSlots {
    pub(crate) bags: BTreeSet<i32>,
    pub(crate) equipment: BTreeSet<i32>,
}

impl From<ItemSlot> for ChangedSlots {
    fn from(slot: ItemSlot) -> Self {
        let mut changes = Self::default();
        match slot {
            ItemSlot::Bag(bag, _) => changes.bags.insert(bag),
            ItemSlot::Equipment(slot) => changes.equipment.insert(slot),
        };
        changes
    }
}

pub(super) fn equip_owned_set(state: &mut LuaState, set: &EquipmentSet) -> LuaResult<bool> {
    let changes = {
        let mut sim = borrow_state_mut(state)?;
        let Some(changes) = relocate_saved_items(&mut sim, set) else {
            return Ok(false);
        };
        finish_set(&mut sim, set.id);
        changes
    };
    publish_changes(state, changes)?;
    Ok(true)
}

pub(crate) fn publish_changes(state: &mut LuaState, changes: ChangedSlots) -> LuaResult<()> {
    refresh_changed_slots(state)?;
    for slot in changes.equipment {
        // VERIFIED (clean room 172, Retail and Mists): the boolean says that the slot is empty.
        let is_empty = !crate::lua_api::methods::borrow_state(state)?
            .player
            .equipped_items
            .contains_key(&slot);
        dispatch_event_now(
            state,
            "PLAYER_EQUIPMENT_CHANGED",
            &[Val::Num(f64::from(slot)), Val::Bool(is_empty)],
        )?;
    }
    new_items::publish_bag_receipts(state, changes.bags)
}

// VERIFIED (R88h237): saved equipment slots refer to instances. INFERRED:
// preflight owned sources, then swap into each saved slot. Leave unevidenced
// empty-slot and missing-instance policies outside this local settlement.
fn relocate_saved_items(sim: &mut SimState, set: &EquipmentSet) -> Option<ChangedSlots> {
    let slots: BTreeSet<_> = set
        .item_ids
        .keys()
        .copied()
        .filter(|slot| !set.ignored_slots.contains(slot))
        .collect();
    for &slot in &slots {
        if !is_carried_source(sim, set, slot) {
            return None;
        }
    }
    let mut changes = ChangedSlots::default();
    for slot in slots {
        let source =
            saved_location(sim, set, slot).expect("validated owned item stays in inventory");
        equip_from_source(sim, source, slot, &mut changes);
    }
    Some(changes)
}

pub(in crate::c_api::item_spell) fn equip_from_source(
    sim: &mut SimState,
    source: ItemSlot,
    slot: i32,
    changes: &mut ChangedSlots,
) {
    match source {
        ItemSlot::Equipment(current) if current == slot => return,
        ItemSlot::Equipment(current) => {
            swap_equipment(sim, current, slot);
            changes.equipment.insert(current);
        }
        ItemSlot::Bag(bag, index) => {
            swap_equipment_and_bag(sim, (bag, index), slot);
            changes.bags.insert(bag);
        }
    }
    changes.equipment.insert(slot);
}

fn is_carried_source(sim: &SimState, set: &EquipmentSet, slot: i32) -> bool {
    match saved_location(sim, set, slot) {
        Some(ItemSlot::Equipment(index)) => sim.player.equipped_items.contains_key(&index),
        Some(ItemSlot::Bag(bag, index)) => {
            (0..=4).contains(&bag) && sim.bag_items[&(bag, index)].stack_count == 1
        }
        None => false,
    }
}

fn swap_equipment(sim: &mut SimState, source: i32, target: i32) {
    item_upgrade_eligibility::swap_locations(
        sim,
        ItemSlot::Equipment(source),
        ItemSlot::Equipment(target),
    );
    swap_entries(&mut sim.player.equipped_items, source, target);
    swap_entries(&mut sim.equipped_item_durability, source, target);
}

fn swap_entries<T>(entries: &mut std::collections::HashMap<i32, T>, source: i32, target: i32) {
    let from_source = entries.remove(&source);
    if let Some(from_target) = entries.remove(&target) {
        entries.insert(source, from_target);
    }
    if let Some(from_source) = from_source {
        entries.insert(target, from_source);
    }
}

// INFERRED (R88h237): an equipped replacement uses the slot vacated by the saved item.
fn swap_equipment_and_bag(sim: &mut SimState, source: (i32, i32), target: i32) {
    item_upgrade_eligibility::swap_locations(
        sim,
        ItemSlot::Bag(source.0, source.1),
        ItemSlot::Equipment(target),
    );
    let incoming = sim
        .inventory_mut()
        .remove_bag_item(source)
        .expect("owned source was resolved");
    if let Some(displaced) = replace_equipped_item(sim, target, incoming) {
        sim.inventory_mut().insert_new_bag_item(source, displaced);
    }
}

fn replace_equipped_item(sim: &mut SimState, target: i32, incoming: BagItem) -> Option<BagItem> {
    keep_bound(sim, target);
    let equipped = crate::c_api::item_spell::equipped_from_bag_item(&incoming);
    let displaced = sim.player.equipped_items.insert(target, equipped);
    let durability = sim.equipped_item_durability.remove(&target);
    if let Some(value) = incoming.durability {
        sim.equipped_item_durability.insert(target, value);
    }
    displaced.map(|item| equipped_cursor_payload(item, durability))
}
