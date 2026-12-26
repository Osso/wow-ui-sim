//! The targeting cursor: a cast without a fitting unit waits for a click on one. The start, the events
//! and the cancel are VERIFIED on Retail, PTR, Forever and Mists where clean room answer 331 (B to D)
//! says so, and INFERRED on Era and Anniversary; each other rule has its own label. UNKNOWN on Wrath,
//! which has no cursor here. See `docs/specs/spell-targeting-cursor.md`.

use super::{execute_spell, named_recipient, reserve_cast_id};
use crate::c_api::target_spell::PendingTargetSpell;
use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::SimState;
use crate::lua_api::game_data::{self, CastRequest, SpellTargetType};
use crate::lua_api::globals::state_backed_queries::dispatch_named_game_error;
use crate::lua_api::methods::{borrow_state, borrow_state_mut};
use crate::lua_api::script_helpers::fire_named_event_state;
use crate::lua_api::spellcast_events::fire_player_cast_event;
use crate::lua_bridge::FromStack;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

pub(super) const HAS_CURSOR: bool = !matches!(ACTIVE, ClientProfile::Wrath);

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum TargetCheck {
    /// The spell can have the unit, or it needs none.
    Fits,
    NeedsCursor,
    NoTarget,
    BadTarget,
}

/// Only a spell with the enemy bit fails without a fitting unit; each other spell starts the cursor.
pub(super) fn check_target(sim: &SimState, request: &CastRequest) -> TargetCheck {
    let spell_id = request.spell_id;
    let unit = request.recipient.as_ref().or(sim.current_target.as_ref());
    let fits = !game_data::spell_names_unit(spell_id)
        || unit.is_some_and(|unit| game_data::spell_can_have(spell_id, unit));
    let needs_enemy = game_data::spell_target_type(spell_id) == SpellTargetType::Harmful;
    let goes_on = !HAS_CURSOR && request.recipient.is_none() && !needs_enemy;
    match unit {
        _ if fits || goes_on => TargetCheck::Fits,
        _ if HAS_CURSOR && !needs_enemy => TargetCheck::NeedsCursor,
        None => TargetCheck::NoTarget,
        Some(_) => TargetCheck::BadTarget,
    }
}

/// The error of a cast without a fitting unit. The two codes are VERIFIED, the texts INFERRED.
pub(super) fn report_target_error(state: &mut LuaState, check: TargetCheck) -> LuaResult<()> {
    if !HAS_CURSOR {
        return Ok(());
    }
    let (code, text) = if check == TargetCheck::NoTarget {
        ("LE_GAME_ERR_GENERIC_NO_TARGET", "ERR_GENERIC_NO_TARGET")
    } else {
        ("LE_GAME_ERR_SPELL_FAILED_S", "SPELL_FAILED_BAD_TARGETS")
    };
    dispatch_named_game_error(state, code, text)
}

pub(super) fn fire_current_cast_changed(state: &mut LuaState, cancelled: bool) {
    fire_named_event_state(state, "CURRENT_SPELL_CAST_CHANGED", &[Val::Bool(cancelled)]);
}

/// Keep the cast until the player gives it a unit.
pub(super) fn start(state: &mut LuaState, request: &CastRequest) -> LuaResult<()> {
    cancel(state)?;
    let waiting = CastRequest {
        recipient: None,
        ..request.clone()
    };
    borrow_state_mut(state)?.pending_target_spell = PendingTargetSpell::of_cast(waiting);
    fire_current_cast_changed(state, false);
    Ok(())
}

/// Drop the cast that waits for a unit. INFERRED: a cast that starts after it drops it too.
/// Returns whether one waited.
pub(crate) fn cancel(state: &mut LuaState) -> LuaResult<bool> {
    let Some(request) = take_waiting(state)? else {
        return Ok(false);
    };
    let cast_id = reserve_cast_id(state)?;
    for event in [
        "UNIT_SPELLCAST_RETICLE_CLEAR",
        "UNIT_SPELLCAST_FAILED_QUIET",
    ] {
        fire_player_cast_event(state, event, cast_id, request.spell_id);
    }
    fire_current_cast_changed(state, true);
    Ok(true)
}

fn take_waiting(state: &LuaState) -> LuaResult<Option<CastRequest>> {
    let mut sim = borrow_state_mut(state)?;
    Ok(std::mem::take(&mut sim.pending_target_spell).into_request())
}

/// The waiting cast with the unit of `token`, if its spell can have that unit.
fn waiting_cast_on(state: &mut LuaState, token: &str) -> LuaResult<Option<CastRequest>> {
    let waiting = borrow_state(state)?.pending_target_spell.request().cloned();
    let Some(request) = waiting else {
        return Ok(None);
    };
    let spell_id = request.spell_id;
    let recipient = named_recipient(state, spell_id, token)?
        .filter(|unit| game_data::spell_can_have(spell_id, unit));
    Ok(recipient.map(|unit| CastRequest {
        recipient: Some(unit),
        ..request
    }))
}

/// The player clicks a unit. UNKNOWN: what a unit that the spell cannot have does; the cast waits on.
pub(crate) fn click_unit(state: &mut LuaState, token: &str) -> LuaResult<()> {
    let Some(request) = waiting_cast_on(state, token)? else {
        return Ok(());
    };
    take_waiting(state)?;
    fire_current_cast_changed(state, false);
    execute_spell(state, &request)
}

/// `SpellTargetUnit(unit)`
pub(super) fn spell_target_unit(state: &mut LuaState) -> LuaResult<u32> {
    if let Some(token) = Option::<String>::from_stack(state, 1)? {
        click_unit(state, &token)?;
    }
    Ok(0)
}

/// `SpellCanTargetUnit(unit)`. INFERRED: the target check of the click.
pub(super) fn spell_can_target_unit(state: &mut LuaState) -> LuaResult<u32> {
    let fits = match Option::<String>::from_stack(state, 1)? {
        Some(token) => waiting_cast_on(state, &token)?.is_some(),
        None => false,
    };
    state.push(Val::Bool(fits));
    Ok(1)
}

/// `SpellIsTargeting()`. An order of the pet that waits for a click is no spell.
pub(super) fn spell_is_targeting(state: &mut LuaState) -> LuaResult<u32> {
    let waits = borrow_state(state)?
        .pending_target_spell
        .request()
        .is_some();
    state.push(Val::Bool(waits));
    Ok(1)
}

/// `SpellStopTargeting()`: whether a cast waited. On Forever, Back and Escape also end the pending
/// order of the pet with it.
pub(super) fn spell_stop_targeting(state: &mut LuaState) -> LuaResult<u32> {
    if !HAS_CURSOR {
        return Ok(0);
    }
    let stopped_order =
        ACTIVE == ClientProfile::WowForever && crate::c_api::pet_orders::cancel_move_to(state)?;
    let stopped_cast = cancel(state)?;
    state.push(Val::Bool(stopped_order || stopped_cast));
    Ok(1)
}
