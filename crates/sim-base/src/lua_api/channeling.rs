use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

use crate::client_profile::{ACTIVE, ClientProfile};

use super::game_data::CastingState;
use super::methods::{borrow_state, borrow_state_mut, create_string};
use super::script_helpers::fire_named_event_state;
use super::spellcast_events::build_player_cast_event_args;
use super::spellcast_events::cast_value;
use super::spellcast_events::player_cast_args;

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

pub fn emit_stop(state: &mut LuaState, cast: &CastingState, complete: bool) -> LuaResult<()> {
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

pub fn stop(state: &mut LuaState, complete: bool) -> LuaResult<bool> {
    let old = borrow_state_mut(state)?.channeling.take();
    if let Some(cast) = &old {
        emit_stop(state, cast, complete)?;
    }
    Ok(old.is_some())
}

/// A newly installed ordinary cast replaces a channel before publishing START.
pub fn cancel_for_cast(state: &mut LuaState) -> LuaResult<()> {
    stop(state, false)?;
    Ok(())
}
