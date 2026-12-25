//! Retail MountJournalDocumentation.lua:11–22. The original UI waits for
//! MOUNT_EQUIPMENT_APPLY_RESULT before it clears its pending equipment slot.
use super::{FromStack, TableBuilder, borrow_state, borrow_state_mut};
use crate::c_api::collections_availability::mount_equipment_eligible;
use crate::c_api::item_location::{ItemSlot, read_numeric_item_slot};
use crate::c_api::item_spell::item_equip::ensure_identity;
use crate::lua_api::SimState;
use crate::lua_api::globals::real::protected_globals::protected_call_refused;
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_bridge::{IntoStack, stack_val};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val, runtime_error};
use sim_inventory::BagItem;
use std::sync::LazyLock;

#[cfg(not(feature = "client-ptr"))]
const EQUIPMENT_CSV: &str =
    include_str!("../../../data/db2/retail-12.1.5.70783/MountEquipment.csv");
#[cfg(feature = "client-ptr")]
const EQUIPMENT_CSV: &str = include_str!("../../../data/db2/ptr-12.1.7.70493/MountEquipment.csv");

static EQUIPMENT_ITEMS: LazyLock<Vec<u32>> = LazyLock::new(|| {
    EQUIPMENT_CSV
        .lines()
        .skip(1)
        .map(|row| row.split(',').nth(1).expect("MountEquipment.Item column"))
        .map(|item| item.parse().expect("pinned mount equipment item ID"))
        .collect()
});

#[derive(Debug, Default)]
pub(super) struct MountEquipment {
    applied: Option<u32>,
    pending: Option<PendingApply>,
}

#[derive(Copy, Clone, Debug)]
struct PendingApply {
    identity: u64,
    item: u32,
    origin: (i32, i32),
}

pub(crate) fn register(builder: TableBuilder) -> LuaResult<TableBuilder> {
    builder
        .set_function("IsItemMountEquipment", is_equipment)?
        .set_function("ApplyMountEquipment", apply)?
        .set_function("IsMountEquipmentApplied", has_applied)?
        .set_function("GetAppliedMountEquipmentID", applied_id)
}

pub(super) fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    builder.set_function("CompleteMountEquipment", complete)
}

fn read_bag(state: &mut LuaState) -> Option<(i32, i32)> {
    let input = stack_val(state, 1);
    match read_numeric_item_slot(state, input)? {
        ItemSlot::Bag(bag, index) => Some((bag, index)),
        ItemSlot::Equipment(_) => None,
    }
}

fn eligible_item(sim: &SimState, origin: (i32, i32)) -> Option<u32> {
    if let Some(item) = sim.bag_items.get(&origin) {
        return is_equipment_stack(item).then_some(item.item_id);
    }
    held_at_source(sim, origin).map(|item| item.item_id)
}

fn is_equipment_stack(item: &BagItem) -> bool {
    item.stack_count > 0 && EQUIPMENT_ITEMS.contains(&item.item_id)
}

// INFERRED (R88h247): only the empty original bag slot resolves the held stack.
pub(crate) fn held_at_source(sim: &SimState, origin: (i32, i32)) -> Option<BagItem> {
    if sim.bag_items.contains_key(&origin) {
        return None;
    }
    super::super::container_inventory::bag_item_on_cursor_at(sim, origin.0, origin.1)
        .filter(is_equipment_stack)
}

pub(crate) fn locked_at_source(sim: &SimState, origin: (i32, i32)) -> bool {
    sim.bag_items.get(&origin).is_some_and(is_equipment_stack)
        && super::super::item_spell::item_equip::is_locked_at(
            sim,
            ItemSlot::Bag(origin.0, origin.1),
        )
}

// The original journal locks before sending a request or showing its pending preview.
// The caller clears the in-flight drag after it locks the returned instance.
pub(crate) fn reserve_cursor_for_lock(sim: &mut SimState, slot: ItemSlot) -> bool {
    let ItemSlot::Bag(bag, index) = slot else {
        return false;
    };
    if held_at_source(sim, (bag, index)).is_none() {
        return false;
    }
    if super::super::item_spell::item_equip::ensure_cursor_identity(sim).is_none() {
        return false;
    }
    super::super::container_inventory::swap_bag_slot_and_cursor(sim, bag, index);
    true
}

fn is_equipment(state: &mut LuaState) -> LuaResult<u32> {
    let origin = read_bag(state);
    let valid = {
        let sim = borrow_state(state)?;
        origin.and_then(|slot| eligible_item(&sim, slot)).is_some()
    };
    valid.into_stack(state)
}

fn apply(state: &mut LuaState) -> LuaResult<u32> {
    if protected_call_refused(state, "C_MountJournal.ApplyMountEquipment", false)? {
        return Ok(0);
    }
    let origin = read_bag(state);
    let pending = {
        let mut sim = borrow_state_mut(state)?;
        origin.and_then(|origin| stage_apply(&mut sim, origin))
    };
    pending.is_some().into_stack(state)
}

fn stage_apply(sim: &mut SimState, origin: (i32, i32)) -> Option<()> {
    let item = eligible_item(sim, origin)?;
    let mount = &sim.scenario_observations.mount_equipment;
    if !mount_equipment_eligible(sim) || mount.pending.is_some() || mount.applied == Some(item) {
        return None;
    }
    let identity = ensure_identity(sim, ItemSlot::Bag(origin.0, origin.1))?;
    sim.scenario_observations.mount_equipment.pending = Some(PendingApply {
        identity,
        item,
        origin,
    });
    Some(())
}

fn applied_id(state: &mut LuaState) -> LuaResult<u32> {
    let applied = borrow_state(state)?
        .scenario_observations
        .mount_equipment
        .applied;
    applied.into_stack(state)
}

fn has_applied(state: &mut LuaState) -> LuaResult<u32> {
    let applied = borrow_state(state)?
        .scenario_observations
        .mount_equipment
        .applied
        .is_some();
    applied.into_stack(state)
}

fn complete(state: &mut LuaState) -> LuaResult<u32> {
    let supplied_success = bool::from_stack(state, 1)?;
    let (request, success) = finish_pending(&mut *borrow_state_mut(state)?, supplied_success)?;
    dispatch_event_now(state, "MOUNT_EQUIPMENT_APPLY_RESULT", &[Val::Bool(success)])?;
    if success {
        dispatch_event_now(state, "BAG_UPDATE", &[Val::Num(request.origin.0.into())])?;
        dispatch_event_now(state, "BAG_UPDATE_DELAYED", &[])?;
    }
    Ok(0)
}

fn finish_pending(sim: &mut SimState, supplied_success: bool) -> LuaResult<(PendingApply, bool)> {
    let request = sim
        .scenario_observations
        .mount_equipment
        .pending
        .take()
        .ok_or_else(|| runtime_error("CompleteMountEquipment: no pending apply"))?;
    let success = supplied_success && consume_item(sim, request);
    if success {
        sim.scenario_observations.mount_equipment.applied = Some(request.item);
    }
    Ok((request, success))
}

fn consume_item(sim: &mut SimState, request: PendingApply) -> bool {
    let Some(item) = sim.bag_items.get_mut(&request.origin) else {
        return false;
    };
    if item.owned_identity != Some(request.identity) || item.stack_count < 1 {
        return false;
    }
    item.stack_count -= 1;
    if item.stack_count == 0 {
        sim.inventory_mut().remove_bag_item(request.origin);
    }
    true
}
