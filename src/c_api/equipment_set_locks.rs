//! Locked items of a saved equipment set.
//! The lock state comes from the inventory, cursor, mail draft and trade models. An
//! `A_Admin.SetEquipmentItemLock` observation for the item ID replaces it.

use crate::c_api::helpers::ensure_namespace;
use crate::c_api::item_spell::item_equip::{find_identity_slot, is_locked_at};
use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::methods::{borrow_state, borrow_state_mut};
use crate::lua_api::state::SimState;
use crate::lua_api::state_types::{CursorInfo, CursorItemOrigin};
use crate::lua_bridge::{FromStack, TableBuilder, stack_val, table_set_rust_fn_static};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

pub(crate) fn supports_item_lock_observations() -> bool {
    matches!(
        ACTIVE,
        ClientProfile::Retail
            | ClientProfile::Ptr
            | ClientProfile::WowForever
            | ClientProfile::Mists
    )
}

// Pinned EquipmentManagerDocumentation.lua:56-69 on Retail/PTR/Forever,
// :53-65 on Mists: required numeric saved-set ID -> non-nil bool.
pub(crate) fn register_query(state: &mut LuaState) -> LuaResult<()> {
    if !supports_item_lock_observations() {
        return Ok(());
    }
    let namespace = ensure_namespace(state, "C_EquipmentSet")?;
    table_set_rust_fn_static(
        state,
        namespace,
        "EquipmentSetContainsLockedItems",
        contains_locked_items,
    )
}

fn contains_locked_items(state: &mut LuaState) -> LuaResult<u32> {
    let set_id = i32::from_stack(state, 1)?;
    let locked = set_contains_locked_items(&*borrow_state(state)?, set_id);
    state.push(Val::Bool(locked));
    Ok(1)
}

/// VERIFIED on Mists (clean room request 118), INFERRED on the other clients: the lock test is
/// that of `IsInventoryItemLocked`; ignored slots and missing items do not count, and combat
/// has no effect. INFERRED: an unknown set has no locked item.
fn set_contains_locked_items(sim: &SimState, set_id: i32) -> bool {
    let manager = &sim.equipment_manager;
    let Some(set) = manager.sets.iter().find(|set| set.id == set_id) else {
        return false;
    };
    let mut managed_items = set
        .item_ids
        .iter()
        .filter(|(slot, _)| !set.ignored_slots.contains(slot));
    managed_items.any(|(slot, &item_id)| {
        let observed = manager.item_lock_observations.get(&item_id).copied();
        observed.unwrap_or_else(|| {
            let identity = set.item_identities.get(slot).copied();
            saved_item_is_locked(sim, item_id, identity)
        })
    })
}

/// An item is locked while the cursor, the mail draft or the trade holds it, or while its
/// inventory slot is locked. Clients that save no item instance compare item IDs.
fn saved_item_is_locked(sim: &SimState, item_id: u32, identity: Option<u64>) -> bool {
    let is_saved_item = |(held_id, held_identity): (u32, Option<u64>)| match identity {
        Some(_) => held_identity == identity,
        None => held_id == item_id,
    };
    held_items(sim).any(is_saved_item)
        || identity
            .and_then(|identity| find_identity_slot(sim, identity))
            .is_some_and(|slot| is_locked_at(sim, slot))
}

/// Item ID and instance of the player's items that are out of their inventory slots.
fn held_items(sim: &SimState) -> impl Iterator<Item = (u32, Option<u64>)> + '_ {
    let cursor = match &sim.cursor_item {
        Some(CursorInfo::Item {
            item_id,
            owned_identity,
            origin: CursorItemOrigin::Bag { .. } | CursorItemOrigin::Equipped { .. },
            ..
        }) => Some((*item_id, *owned_identity)),
        _ => None,
    };
    let mail = sim.player.send_mail_items.iter().flatten();
    let trade = sim.active_trade.iter().flat_map(|trade| &trade.bag_offers);
    let bag_items = mail
        .map(|draft| &draft.item)
        .chain(trade.flatten().map(|offer| &offer.item));
    cursor
        .into_iter()
        .chain(bag_items.map(|item| (item.item_id, item.owned_identity)))
}

pub(crate) fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    if !supports_item_lock_observations() {
        return Ok(builder);
    }
    builder
        .set_function("SetEquipmentItemLock", set_item_lock)?
        .set_function("ClearEquipmentItemLock", clear_item_lock)
}

fn set_item_lock(state: &mut LuaState) -> LuaResult<u32> {
    let item_id = u32::from_stack(state, 1)?;
    let Val::Bool(locked) = stack_val(state, 2) else {
        return Err(rilua::runtime_error(
            "A_Admin.SetEquipmentItemLock requires an explicit boolean lock observation",
        ));
    };
    borrow_state_mut(state)?
        .equipment_manager
        .item_lock_observations
        .insert(item_id, locked);
    Ok(0)
}

fn clear_item_lock(state: &mut LuaState) -> LuaResult<u32> {
    let item_id = u32::from_stack(state, 1)?;
    borrow_state_mut(state)?
        .equipment_manager
        .item_lock_observations
        .remove(&item_id);
    Ok(0)
}
