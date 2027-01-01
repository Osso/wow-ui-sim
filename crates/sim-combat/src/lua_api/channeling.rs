//! Simulator channel lifecycle; no spell damage or native interrupt attribution.
pub(crate) use sim_base::lua_api::channeling::cancel_for_cast;
use sim_base::lua_api::channeling::emit_stop;
pub(crate) use sim_base::lua_api::channeling::stop;
#[cfg(feature = "player-cast-durations")]
mod durations;
#[cfg(feature = "player-cast-durations")]
pub mod inputs;
#[cfg(feature = "player-cast-durations")]
mod queries;

#[cfg(modern_retail_api)]
pub mod release;
#[cfg(feature = "player-cast-durations")]
pub(crate) fn register_queries(lua: &mut rilua::Lua) -> rilua::LuaResult<()> {
    queries::register_queries(lua)?;
    durations::register(lua)
}

use rilua::LuaResult;
use rilua::vm::state::LuaState;

use super::game_data::CastingState;
use super::globals::combat_verbs::can_stop_casting;
use super::methods::borrow_state;
use super::methods::borrow_state_mut;
use super::spellcast_events::fire_player_cast_canceled;

/// Called at the existing OnUpdate boundary, using the same clock as GetTime.
pub fn tick(state: &mut LuaState) -> LuaResult<()> {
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
