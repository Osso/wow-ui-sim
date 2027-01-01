//! Explicit simulator inputs for the currently active timed cast.
use crate::lua_api::methods::borrow_state_mut;
use crate::lua_api::spellcast_events::fire_player_cast_event;
use crate::lua_bridge::stack_val;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val, runtime_error};

pub fn delay_casting(state: &mut LuaState) -> LuaResult<u32> {
    let Val::Num(seconds) = stack_val(state, 1) else {
        return Err(runtime_error(
            "DelayCasting requires nonnegative finite seconds",
        ));
    };
    if !seconds.is_finite() || seconds < 0.0 {
        return Err(runtime_error(
            "DelayCasting requires nonnegative finite seconds",
        ));
    }
    let identity = extend_cast(state, seconds)?;
    if let Some((cast_id, spell_id)) = identity {
        fire_player_cast_event(state, "UNIT_SPELLCAST_DELAYED", cast_id, spell_id);
    }
    state.push(Val::Bool(identity.is_some()));
    Ok(1)
}

fn extend_cast(state: &mut LuaState, seconds: f64) -> LuaResult<Option<(u32, u32)>> {
    let mut sim = borrow_state_mut(state)?;
    let Some(cast) = sim.casting.as_mut() else {
        return Ok(None);
    };
    let duration = cast.duration + seconds;
    let end = cast.start_time + duration;
    let delay = cast.delay_time + seconds;
    let finite_timing = (end * 1000.0).is_finite() && (delay * 1000.0).is_finite();
    if !finite_timing {
        return Err(runtime_error("DelayCasting would overflow cast timing"));
    }
    cast.duration = duration;
    cast.delay_time = delay;
    Ok(Some((cast.cast_id, cast.spell_id)))
}

pub fn take_ended_cast(
    state: &mut LuaState,
) -> LuaResult<Option<crate::lua_api::game_data::CastingState>> {
    let mut sim = borrow_state_mut(state)?;
    crate::lua_api::spellcast_events::clear_replaced_specialization(&mut sim);
    Ok(sim.casting.take())
}
