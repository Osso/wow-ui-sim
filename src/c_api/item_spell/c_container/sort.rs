//! INFERRED (R88h145): stable item-ID order within each carried bag.

use std::collections::HashMap;

use crate::c_api::c_challenge_mode::KeystoneLocation;
use crate::c_api::item_location::ItemSlot;
use crate::lua_api::SimState;
use crate::lua_api::globals::state_backed_queries::{
    dispatch_event_now, dispatch_named_game_error,
};
use crate::lua_api::methods::{borrow_state, borrow_state_mut};
use crate::lua_bridge::FromStack;
use rilua::{LuaResult, Val, vm::state::LuaState};

use super::{BAG_SLOT_FLAG_DISABLE_AUTO_SORT, bag_slot_flag_is_set};

type Slot = (i32, i32);

/// VERIFIED (clean room 270, Retail 70688): one locked carried item refuses the whole sort.
/// INFERRED: PTR and WoW Forever do the same.
pub(super) fn sort_bags(state: &mut LuaState) -> LuaResult<u32> {
    if has_locked_carried_item(&*borrow_state(state)?) {
        dispatch_named_game_error(state, "LE_GAME_ERR_ITEM_LOCKED", "ERR_ITEM_LOCKED")?;
        return Ok(0);
    }
    // The carried bags; the modern clients include BagIndex.ReagentBag.
    let bags = sim_inventory::CARRIED_BAG_IDS
        .filter(|&bag| !bag_slot_flag_is_set(state, bag, BAG_SLOT_FLAG_DISABLE_AUTO_SORT))
        .collect::<Vec<_>>();
    sort_and_notify(state, bags)
}

fn has_locked_carried_item(sim: &SimState) -> bool {
    sim.bag_items.keys().any(|&(bag, slot)| {
        sim_inventory::CARRIED_BAG_IDS.contains(&bag)
            && super::super::item_equip::is_locked_at(sim, ItemSlot::Bag(bag, slot))
    })
}

pub(super) fn sort_bank(state: &mut LuaState) -> LuaResult<u32> {
    let bank = i32::from_stack(state, 1)?;
    queue_bank_sort(state, bank)
}

pub(super) fn sort_character_bank(state: &mut LuaState) -> LuaResult<u32> {
    queue_bank_sort(state, sim_inventory::CHARACTER_BANK_TYPE)
}

pub(super) fn sort_account_bank(state: &mut LuaState) -> LuaResult<u32> {
    queue_bank_sort(state, sim_inventory::ACCOUNT_BANK_TYPE)
}

fn queue_bank_sort(state: &mut LuaState, bank: i32) -> LuaResult<u32> {
    let schedule = {
        let mut sim = borrow_state_mut(state)?;
        if purchased_bank_bags(&sim, bank).is_empty()
            || sim.forever_startup.pending_bank_sorts.contains(&bank)
        {
            return Ok(0);
        }
        let pending = &mut sim.forever_startup.pending_bank_sorts;
        let schedule = pending.is_empty();
        pending.push(bank);
        schedule
    };
    if schedule {
        crate::lua_api::timer_layout::defer_rust_event(
            state,
            complete_bank_sorts,
            "bank sort completion",
        )?;
    }
    Ok(0)
}

// INFERRED: a later timer boundary applies the local ordering without merging stacks.
fn complete_bank_sorts(state: &mut LuaState) -> LuaResult<u32> {
    let bags = {
        let mut sim = borrow_state_mut(state)?;
        let banks = std::mem::take(&mut sim.forever_startup.pending_bank_sorts);
        banks
            .into_iter()
            .flat_map(|bank| purchased_bank_bags(&sim, bank))
            .collect()
    };
    sort_and_notify(state, bags)
}

fn purchased_bank_bags(sim: &SimState, bank: i32) -> Vec<i32> {
    let model = &sim.forever_startup;
    if !model.viewable_bank_types.contains(&bank)
        || model.bank_locked_reasons.get(&bank).copied().unwrap_or(0) != 0
    {
        return Vec::new();
    }
    model
        .purchased_bank_tabs
        .get(&bank)
        .into_iter()
        .flatten()
        .map(|tab| tab.id as i32)
        .collect()
}

fn sort_and_notify(state: &mut LuaState, bags: Vec<i32>) -> LuaResult<u32> {
    let changed = sort_selected_bags(&mut *borrow_state_mut(state)?, bags);
    for bag in &changed {
        dispatch_event_now(state, "BAG_UPDATE", &[Val::Num((*bag).into())])?;
    }
    if !changed.is_empty() {
        dispatch_event_now(state, "BAG_UPDATE_DELAYED", &[])?;
    }
    Ok(0)
}

fn sort_selected_bags(sim: &mut SimState, bags: Vec<i32>) -> Vec<i32> {
    let mut changed = Vec::new();
    for bag in bags {
        let moves = plan_bag_sort(sim, bag);
        if !moves.is_empty() {
            move_bag_items(sim, &moves);
            changed.push(bag);
        }
    }
    changed
}

fn plan_bag_sort(sim: &SimState, bag: i32) -> Vec<(Slot, Slot)> {
    let mut slots: Vec<_> = (1..=sim.inventory().bag_num_slots(bag))
        .map(|slot| (bag, slot))
        .filter(|&slot| can_sort_slot(sim, slot))
        .collect();
    if sim.container_preferences.sort_bags_right_to_left {
        slots.reverse();
    }
    let mut items: Vec<_> = slots
        .iter()
        .copied()
        .filter_map(|slot| sim.bag_items.get(&slot).map(|item| (item.item_id, slot)))
        .collect();
    items.sort_by_key(|&(item_id, _)| item_id);
    items
        .into_iter()
        .map(|(_, old)| old)
        .zip(slots)
        .filter(|(old, new)| old != new)
        .collect()
}

fn can_sort_slot(sim: &SimState, (bag, slot): Slot) -> bool {
    let keystone = KeystoneLocation::Bag(bag, slot);
    !super::super::item_equip::is_locked_at(sim, ItemSlot::Bag(bag, slot))
        && sim.keystone.selected_location != Some(keystone)
        && !sim.keystone.item_modifiers.contains_key(&keystone)
}

fn move_bag_items(sim: &mut SimState, moves: &[(Slot, Slot)]) {
    crate::c_api::item_upgrade_eligibility::move_bag_observations(sim, moves);
    move_slot_values(&mut sim.bag_items, moves);
    move_slot_values(&mut sim.bag_item_tooltip_sell_price_statuses, moves);
    move_slot_values(&mut sim.bag_item_repair_costs, moves);
    let new = moves
        .iter()
        .filter_map(|(old, new)| sim.new_bag_items.remove(old).then_some(*new))
        .collect::<Vec<_>>();
    sim.new_bag_items.extend(new);
}

fn move_slot_values<T>(values: &mut HashMap<Slot, T>, moves: &[(Slot, Slot)]) {
    let moved = moves
        .iter()
        .map(|(old, new)| (*new, values.remove(old)))
        .collect::<Vec<_>>();
    for (new, value) in moved {
        match value {
            Some(value) => {
                values.insert(new, value);
            }
            None => {
                values.remove(&new);
            }
        }
    }
}
