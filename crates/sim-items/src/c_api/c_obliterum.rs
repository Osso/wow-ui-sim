//! The Obliterum Forge: the pending item, its lock and the cast that destroys it. The rules of the
//! client are VERIFIED (clean-room 542) unless noted. See `docs/specs/obliterum-forge.md`.

use crate::c_api::cursor_hold::{held_slot, publish_source, take_from_slot};
use crate::c_api::item_location::ItemSlot;
use crate::c_api::item_spell::item_equip::{
    dispatch_lock_transition, ensure_identity, find_identity_slot, set_lock_reason,
};
use crate::c_api::item_spell::item_link_for_id;
use crate::lua_api::SimState;
use crate::lua_api::globals::real::cursor_model;
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::{borrow_state, borrow_state_mut, create_string};
use crate::lua_api::state::CursorInfo;
use crate::lua_bridge::{FromStack, TableBuilder};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};
use sim_base::c_api::c_obliterum::PendingItem;

pub const OBLITERATE_SPELL: u32 = 193_024;
/// `Enum.PlayerInteractionType.ObliterumForge`.
pub const FORGE_INTERACTION: i32 = 39;
/// INFERRED (simulator representation): the bit is not a native reason value.
const LOCK_REASON: u32 = 8;

pub fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    builder
        .set_function("SetPendingObliterateItem", supply_pending)?
        .set_function("SetObliterateItemEligible", set_eligible)
}

fn supply_pending(state: &mut LuaState) -> LuaResult<u32> {
    let id = Option::<u32>::from_stack(state, 1)?;
    let link = Option::<String>::from_stack(state, 2)?;
    let pending = match (id, link) {
        (Some(item_id), Some(link)) if item_id > 0 && !link.is_empty() => Some(PendingItem {
            item_id,
            link,
            identity: None,
        }),
        (None, None) => None,
        _ => {
            return Err(rilua::runtime_error(
                "Expected obliterate item ID and link, or nil",
            ));
        }
    };
    set_pending(state, pending)?;
    Ok(0)
}

fn set_eligible(state: &mut LuaState) -> LuaResult<u32> {
    let id = u32::from_stack(state, 1)?;
    let enabled = bool::from_stack(state, 2)?;
    let eligible = &mut borrow_state_mut(state)?.obliterum.eligible;
    if enabled {
        eligible.insert(id);
    } else {
        eligible.remove(&id);
    }
    Ok(0)
}

pub fn close_forge(state: &mut LuaState) -> LuaResult<u32> {
    set_pending(state, None)?;
    super::c_player_interaction_manager::clear_interaction_type(state, FORGE_INTERACTION)?;
    Ok(0)
}

pub fn clear_pending(state: &mut LuaState) -> LuaResult<u32> {
    set_pending(state, None)?;
    Ok(0)
}

/// The lock follows the pending item. An unchanged item sends no event.
fn set_pending(state: &mut LuaState, item: Option<PendingItem>) -> LuaResult<()> {
    let new_identity = item.as_ref().and_then(|item| item.identity);
    let old = {
        let pending = &mut borrow_state_mut(state)?.obliterum.pending;
        if *pending == item {
            return Ok(());
        }
        std::mem::replace(pending, item)
    };
    set_lock(state, old.and_then(|item| item.identity), false)?;
    set_lock(state, new_identity, true)?;
    dispatch_event_now(state, "OBLITERUM_FORGE_PENDING_ITEM_CHANGED", &[])
}

fn set_lock(state: &mut LuaState, identity: Option<u64>, locked: bool) -> LuaResult<()> {
    let changed_slot = {
        let mut sim = borrow_state_mut(state)?;
        let place = identity.and_then(|id| Some((id, find_identity_slot(&sim, id)?)));
        place.and_then(|(id, slot)| {
            set_lock_reason(&mut sim, slot, id, LOCK_REASON, locked).then_some(slot)
        })
    };
    match changed_slot {
        Some(slot) => dispatch_lock_transition(state, slot, locked),
        None => Ok(()),
    }
}

pub fn pending_id(state: &mut LuaState) -> LuaResult<u32> {
    let sim = borrow_state(state)?;
    let id = sim.obliterum.pending.as_ref().map(|item| item.item_id);
    drop(sim);
    state.push(id.map_or(Val::Nil, |id| Val::Num(f64::from(id))));
    Ok(1)
}

pub fn pending_link(state: &mut LuaState) -> LuaResult<u32> {
    let sim = borrow_state(state)?;
    let link = sim.obliterum.pending.as_ref().map(|item| item.link.clone());
    drop(sim);
    let value = link.map_or(Val::Nil, |link| create_string(state, &link));
    state.push(value);
    Ok(1)
}

pub fn obliterate_spell(state: &mut LuaState) -> LuaResult<u32> {
    state.push(Val::Num(f64::from(OBLITERATE_SPELL)));
    Ok(1)
}

/// `DropPendingObliterateItemFromCursor() -> accepted`. A cursor without an item resets the pending
/// item. A refused item stays on the cursor, without an error message.
pub fn drop_from_cursor(state: &mut LuaState) -> LuaResult<u32> {
    if !borrow_state(state)?.player.present {
        return Ok(0);
    }
    let holds_item = matches!(
        borrow_state(state)?.cursor_item,
        Some(CursorInfo::Item { .. })
    );
    let item = eligible_cursor_item(&mut *borrow_state_mut(state)?);
    let accepted = item.is_some() || !holds_item;
    if accepted {
        set_pending(state, item)?;
        cursor_model::clear_and_announce(state)?;
    }
    state.push(Val::Bool(accepted));
    Ok(1)
}

pub fn can_obliterate_cursor_item(state: &mut LuaState) -> LuaResult<u32> {
    if !borrow_state(state)?.player.present {
        return Ok(0);
    }
    let eligible = eligible_cursor_item(&mut *borrow_state_mut(state)?).is_some();
    state.push(Val::Bool(eligible));
    Ok(1)
}

fn eligible_cursor_item(sim: &mut SimState) -> Option<PendingItem> {
    let slot: ItemSlot = held_slot(sim)?;
    let item_id = slot.item_id(sim)?;
    let identity = ensure_identity(sim, slot);
    let pending = sim.obliterum.pending.as_ref();
    if let Some(same) = pending.filter(|item| item.identity == identity) {
        return Some(same.clone());
    }
    if !sim.obliterum.eligible.contains(&item_id) {
        return None;
    }
    Some(PendingItem {
        item_id,
        link: item_link_for_id(sim, item_id)?,
        identity,
    })
}

/// INFERRED: the server destroys one item when the cast succeeds. What it gives for the item is
/// UNKNOWN, so nothing is added.
pub fn finish_cast(state: &mut LuaState) -> LuaResult<()> {
    let slot = {
        let mut sim = borrow_state_mut(state)?;
        let identity = sim.obliterum.casting.take();
        let slot = identity.and_then(|id| find_identity_slot(&sim, id));
        slot.filter(|&slot| take_from_slot(&mut sim, slot, 1).is_some())
    };
    match slot {
        Some(slot) => publish_source(state, Some(slot)),
        None => Ok(()),
    }
}
