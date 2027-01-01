use crate::lua_api::spellcast_events::{
    fire_player_cast_canceled, fire_player_cast_event, release_global_cooldown,
};
use crate::lua_bridge::stack_val;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val, runtime_error};
pub(super) use sim_system::lua_api::globals::admin::cast_inputs::delay_casting;
use sim_system::lua_api::globals::admin::cast_inputs::take_ended_cast;

pub(super) fn fail_casting(state: &mut LuaState) -> LuaResult<u32> {
    let quiet = match stack_val(state, 1) {
        Val::Nil => false,
        Val::Bool(value) => value,
        _ => return Err(runtime_error("FailCasting quiet must be a boolean")),
    };
    let cast = take_ended_cast(state)?;
    if let Some(cast) = &cast {
        release_global_cooldown(state)?;
        let event = if quiet {
            "UNIT_SPELLCAST_FAILED_QUIET"
        } else {
            "UNIT_SPELLCAST_FAILED"
        };
        fire_player_cast_event(state, event, cast.cast_id, cast.spell_id);
        fire_player_cast_event(state, "UNIT_SPELLCAST_STOP", cast.cast_id, cast.spell_id);
    }
    state.push(Val::Bool(cast.is_some()));
    Ok(1)
}

/// The player cancels the cast: the events of `SpellStopCasting` for an ordinary cast.
pub(super) fn stop_casting(state: &mut LuaState) -> LuaResult<u32> {
    if let Some(cast) = take_ended_cast(state)? {
        fire_player_cast_canceled(state, cast.cast_id, cast.spell_id)?;
    }
    Ok(0)
}
