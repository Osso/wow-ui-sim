//! Simulator channel lifecycle; no spell damage or native interrupt attribution.
#[cfg(feature = "player-cast-durations")]
mod durations;
#[cfg(feature = "player-cast-durations")]
mod inputs;
#[cfg(feature = "player-cast-durations")]
mod queries;

#[cfg(modern_retail_api)]
pub(crate) mod release;

#[cfg(feature = "player-cast-durations")]
pub(crate) use inputs::{
    start_channel, start_empower, stop_channel, update_channel, update_empower,
};
#[cfg(feature = "player-cast-durations")]
pub(crate) fn register_queries(lua: &mut rilua::Lua) -> rilua::LuaResult<()> {
    queries::register_queries(lua)?;
    durations::register(lua)
}

use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

use crate::client_profile::{ACTIVE, ClientProfile};

use super::game_data::CastingState;
use super::globals::combat_verbs::can_stop_casting;
use super::methods::{borrow_state, borrow_state_mut, create_string};
use super::script_helpers::fire_named_event_state;
use super::spellcast_events::{
    build_player_cast_event_args, cast_value, fire_player_cast_canceled, player_cast_args,
};

fn actor_guid(state: &LuaState) -> LuaResult<String> {
    let sim = borrow_state(state)?;
    Ok(super::globals::unit_misc::guid_for_unit(&sim, "player"))
}

/// VERIFIED on Mists (clean room request 106): the cast GUID and `interruptedBy` are nil at
/// each end of a channel. INFERRED on Era and Anniversary. Wrath has neither argument.
fn emit_classic_stop(state: &mut LuaState, cast: &CastingState) {
    const EVENT: &str = "UNIT_SPELLCAST_CHANNEL_STOP";
    let mut args = build_player_cast_event_args(state, EVENT, cast.cast_id, cast.spell_id);
    if ACTIVE != ClientProfile::Wrath {
        args.insert(3, Val::Nil);
    }
    fire_named_event_state(state, EVENT, &args);
}

fn emit_stop(state: &mut LuaState, cast: &CastingState, complete: bool) -> LuaResult<()> {
    if !ACTIVE.shares_retail_12_api() {
        emit_classic_stop(state, cast);
        return Ok(());
    }
    let actor = if complete {
        None
    } else {
        Some(actor_guid(state)?)
    };
    let [unit, guid, spell, bar] = player_cast_args(state, cast.cast_id, cast.spell_id);
    let interrupted_by = actor
        .as_deref()
        .map_or(Val::Nil, |s| create_string(state, s));
    let interrupted_by = cast_value(state, cast.spell_id, interrupted_by);
    if cast.empower.is_some() {
        let ended = cast_value(state, cast.spell_id, Val::Bool(complete));
        fire_named_event_state(
            state,
            "UNIT_SPELLCAST_EMPOWER_STOP",
            &[unit, guid, spell, ended, interrupted_by, bar],
        );
    } else {
        fire_named_event_state(
            state,
            "UNIT_SPELLCAST_CHANNEL_STOP",
            &[unit, guid, spell, interrupted_by, bar],
        );
    }
    Ok(())
}

pub(crate) fn stop(state: &mut LuaState, complete: bool) -> LuaResult<bool> {
    let old = borrow_state_mut(state)?.channeling.take();
    if let Some(cast) = &old {
        emit_stop(state, cast, complete)?;
    }
    Ok(old.is_some())
}

/// Called at the existing OnUpdate boundary, using the same clock as GetTime.
pub(crate) fn tick(state: &mut LuaState) -> LuaResult<()> {
    let old = {
        let mut sim = borrow_state_mut(state)?;
        let now = sim.clock_elapsed().as_secs_f64();
        let due = sim
            .channeling
            .as_ref()
            .is_some_and(|cast| now >= cast.completion_time());
        if due { sim.channeling.take() } else { None }
    };
    if let Some(cast) = old {
        emit_stop(state, &cast, true)?;
    }
    Ok(())
}

/// A newly installed ordinary cast replaces a channel before publishing START.
pub(crate) fn cancel_for_cast(state: &mut LuaState) -> LuaResult<()> {
    stop(state, false)?;
    Ok(())
}

fn is_current(state: &LuaState, id: u32) -> LuaResult<bool> {
    Ok(borrow_state(state)?
        .channeling
        .as_ref()
        .is_some_and(|cast| cast.cast_id == id))
}

fn install_incoming(
    state: &mut LuaState,
    mut incoming: CastingState,
) -> LuaResult<(Option<CastingState>, Option<CastingState>, u32)> {
    let mut sim = borrow_state_mut(state)?;
    incoming.cast_id = sim.next_cast_id;
    sim.next_cast_id = sim.next_cast_id.wrapping_add(1);
    let id = incoming.cast_id;
    super::spellcast_events::clear_replaced_specialization(&mut sim);
    let old_cast = sim.casting.take_if(|cast| can_stop_casting(cast));
    let old_channel = sim.channeling.replace(incoming);
    Ok((old_cast, old_channel, id))
}

/// Install `incoming` in place of the active cast or channel and publish its start. The Auto
/// Attack marker of the Classic clients stays.
pub(crate) fn replace(state: &mut LuaState, incoming: CastingState) -> LuaResult<()> {
    let spell = incoming.spell_id;
    let empowered = incoming.empower.is_some();
    let (old_cast, old_channel, id) = install_incoming(state, incoming)?;
    if let Some(cast) = old_cast {
        fire_player_cast_canceled(state, cast.cast_id, cast.spell_id)?;
    }
    if let Some(cast) = old_channel {
        emit_stop(state, &cast, false)?;
    }
    if is_current(state, id)? {
        let event = if empowered {
            "UNIT_SPELLCAST_EMPOWER_START"
        } else {
            "UNIT_SPELLCAST_CHANNEL_START"
        };
        super::spellcast_events::fire_player_cast_event(state, event, id, spell);
    }
    Ok(())
}
