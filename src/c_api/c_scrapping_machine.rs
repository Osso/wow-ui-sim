//! Pending item projection for the scrapping-machine panel.

use std::collections::BTreeMap;

use crate::c_api::item_location::{ItemSlot, read_numeric_item_slot};
use crate::c_api::item_spell::item_equip::{ensure_identity, find_identity_slot};
use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::methods::{borrow_state, borrow_state_mut};
use crate::lua_api::script_helpers::fire_named_event_state;
use crate::lua_bridge::{FromStack, TableBuilder, stack_val, table_set_rust_fn_static};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val, runtime_error};

pub(crate) type ScrapQueue = BTreeMap<u32, u64>;

fn supported() -> bool {
    matches!(
        ACTIVE,
        ClientProfile::Retail | ClientProfile::Ptr | ClientProfile::WowForever
    )
}

pub(crate) fn register(state: &mut LuaState) -> LuaResult<()> {
    if !supported() {
        return Ok(());
    }
    let namespace = super::ensure_namespace(state, "C_ScrappingMachineUI")?;
    for name in ["CloseScrappingMachine", "RemoveAllScrapItems"] {
        table_set_rust_fn_static(state, namespace, name, clear_queue)?;
    }
    table_set_rust_fn_static(state, namespace, "ValidateScrappingList", validate_queue)?;
    table_set_rust_fn_static(state, namespace, "HasScrappableItems", has_scrappable_items)?;
    table_set_rust_fn_static(
        state,
        namespace,
        "GetCurrentPendingScrapItemLocationByIndex",
        pending_item_location,
    )
}

pub(crate) fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    if !supported() {
        return Ok(builder);
    }
    builder.set_function("SetPendingScrapItem", set_pending_item)
}

fn clear_queue(state: &mut LuaState) -> LuaResult<u32> {
    let queue = std::mem::take(&mut borrow_state_mut(state)?.scrap_queue);
    notify_changed(state, !queue.is_empty());
    Ok(0)
}

fn validate_queue(state: &mut LuaState) -> LuaResult<u32> {
    let removed = {
        let mut sim = borrow_state_mut(state)?;
        let mut queue = std::mem::take(&mut sim.scrap_queue);
        let before = queue.len();
        queue.retain(|_, identity| find_identity_slot(&sim, *identity).is_some());
        let removed = before != queue.len();
        sim.scrap_queue = queue;
        removed
    };
    notify_changed(state, removed);
    Ok(0)
}

// ScrappingMachineUIDocumentation.lua:60 (Retail, PTR, Forever).
fn has_scrappable_items(state: &mut LuaState) -> LuaResult<u32> {
    let sim = borrow_state(state)?;
    let any = sim
        .scrap_queue
        .values()
        .any(|id| find_identity_slot(&sim, *id).is_some());
    drop(sim);
    state.push(Val::Bool(any));
    Ok(1)
}

// ScrappingMachineUIDocumentation.lua:25 (Retail, PTR, Forever).
fn pending_item_location(state: &mut LuaState) -> LuaResult<u32> {
    let index = u32::from_stack(state, 1)?;
    let slot = {
        let sim = borrow_state(state)?;
        sim.scrap_queue
            .get(&index)
            .and_then(|id| find_identity_slot(&sim, *id))
    };
    let Some(slot) = slot else { return Ok(0) };
    let item = crate::c_api::c_cursor::item_location_val(state, slot.cursor_origin());
    state.push(item);
    Ok(1)
}

fn set_pending_item(state: &mut LuaState) -> LuaResult<u32> {
    let index = u32::from_stack(state, 1)?;
    let location = stack_val(state, 2);
    let changed = if location.is_nil() {
        borrow_state_mut(state)?
            .scrap_queue
            .remove(&index)
            .is_some()
    } else {
        let slot = read_numeric_item_slot(state, location)
            .ok_or_else(|| runtime_error("SetPendingScrapItem: expected ItemLocation or nil"))?;
        supply_item(state, index, slot)?
    };
    notify_changed(state, changed);
    Ok(0)
}

fn supply_item(state: &mut LuaState, index: u32, slot: ItemSlot) -> LuaResult<bool> {
    let mut sim = borrow_state_mut(state)?;
    let identity = ensure_identity(&mut sim, slot)
        .ok_or_else(|| runtime_error("SetPendingScrapItem: location has no owned item"))?;
    sim.scrap_queue
        .retain(|key, id| *key == index || *id != identity);
    Ok(sim.scrap_queue.insert(index, identity) != Some(identity))
}

fn notify_changed(state: &mut LuaState, changed: bool) {
    if changed {
        fire_named_event_state(state, "SCRAPPING_MACHINE_PENDING_ITEM_CHANGED", &[]);
    }
}
