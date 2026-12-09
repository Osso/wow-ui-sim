//! Local responses to the original equip and account-conversion popups.

use super::{PendingEquip, StagedEquip, find_identity_slot, is_locked_at, submit_request};
use crate::c_api::helpers::read_untainted_signed32_argument;
use crate::lua_api::globals::real::cursor_model;
use crate::lua_api::methods::{borrow_state, borrow_state_mut};
use crate::lua_api::state::CursorInfo;
use rilua::{LuaResult, vm::state::LuaState};

// R88h240: both equip responses consume a pending operation index, not an
// inventory slot. Take the record before publishing any cursor/lock events.
fn take_equip(state: &mut LuaState, api: &str) -> LuaResult<Option<PendingEquip>> {
    let index = read_untainted_signed32_argument(state, 1, api, "index")?;
    let Ok(index) = usize::try_from(index) else {
        return Ok(None);
    };
    let mut sim = borrow_state_mut(state)?;
    if !sim.player.present {
        return Ok(None);
    }
    Ok(sim
        .item_equip
        .confirmations
        .get_mut(index)
        .and_then(Option::take))
}

pub(crate) fn equip_pending(state: &mut LuaState) -> LuaResult<u32> {
    let Some(pending) = take_equip(state, "EquipPendingItem")? else {
        return Ok(0);
    };
    let staged = {
        let sim = borrow_state(state)?;
        find_identity_slot(&sim, pending.identity)
            .filter(|slot| {
                slot.item_id(&sim) == Some(pending.item_id) && !is_locked_at(&sim, *slot)
            })
            .map(|source| StagedEquip {
                identity: pending.identity,
                item_id: pending.item_id,
                source,
            })
    };
    if let Some(staged) = staged {
        submit_request(state, staged, pending.destination)?;
        if holds_identity(state, pending.identity)? {
            cursor_model::clear_retaining_equip_lock(state)?;
        }
    }
    Ok(0)
}

#[cfg(feature = "client-retail")]
pub(crate) fn cancel_equip(state: &mut LuaState) -> LuaResult<u32> {
    if let Some(pending) = take_equip(state, "CancelPendingEquip")? {
        clear_held_item(state, pending.identity)?;
    }
    Ok(0)
}

pub(crate) fn convert_pending(state: &mut LuaState) -> LuaResult<u32> {
    let Some(pending) = take_conversion(state)? else {
        return Ok(0);
    };
    let mut sim = borrow_state_mut(state)?;
    let present = find_identity_slot(&sim, pending.identity)
        .is_some_and(|slot| slot.item_id(&sim) == Some(pending.item_id));
    if present {
        sim.item_equip.conversion_requests.push(pending.identity);
    }
    drop(sim);
    // INFERRED: keep the local request lock until a reply. Do not bind the item here.
    if holds_identity(state, pending.identity)? {
        if present {
            cursor_model::clear_retaining_equip_lock(state)?;
        } else {
            cursor_model::clear(state)?;
        }
    }
    Ok(0)
}

pub(crate) fn clear_conversion(state: &mut LuaState) -> LuaResult<u32> {
    if let Some(pending) = take_conversion(state)? {
        clear_held_item(state, pending.identity)?;
    }
    Ok(0)
}

fn take_conversion(state: &mut LuaState) -> LuaResult<Option<PendingEquip>> {
    let mut sim = borrow_state_mut(state)?;
    if !sim.player.present {
        return Ok(None);
    }
    Ok(sim.item_equip.pending_confirmation.take())
}

fn holds_identity(state: &LuaState, identity: u64) -> LuaResult<bool> {
    let sim = borrow_state(state)?;
    Ok(
        matches!(sim.cursor_item, Some(CursorInfo::Item { owned_identity: Some(held), .. }) if held == identity),
    )
}

fn clear_held_item(state: &mut LuaState, identity: u64) -> LuaResult<()> {
    if holds_identity(state, identity)? {
        cursor_model::clear(state)?;
    }
    Ok(())
}
