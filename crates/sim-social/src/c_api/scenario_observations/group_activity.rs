use super::borrow_state_mut;
use super::project;
use super::read_input;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

pub fn supply(state: &mut LuaState) -> LuaResult<u32> {
    let observation = read_input(state)?;
    borrow_state_mut(state)?
        .scenario_observations
        .group_activity = observation;
    Ok(0)
}

pub fn invitations_allowed(state: &mut LuaState) -> LuaResult<u32> {
    project(state, |o| Val::Bool(o.group_activity.invitations_allowed))
}

pub fn delve_complete(state: &mut LuaState) -> LuaResult<u32> {
    project(state, |o| Val::Bool(o.group_activity.delve_complete))
}

pub fn delve_in_progress(state: &mut LuaState) -> LuaResult<u32> {
    project(state, |o| {
        Val::Bool(o.group_activity.delve_in_progress && !o.group_activity.delve_complete)
    })
}

/// VERIFIED (clean-room 508-B): the call only asks the server. INFERRED from stock LFGUtil.lua:38:
/// the server moves the player out of a completed delve only, and the delve ends for the player.
/// UNKNOWN: the message of a refusal, so none is sent.
pub fn teleport_out_of_delve(state: &mut LuaState) -> LuaResult<u32> {
    let activity = &mut borrow_state_mut(state)?
        .scenario_observations
        .group_activity;
    if activity.delve_complete {
        activity.delve_complete = false;
        activity.delve_in_progress = false;
    }
    Ok(0)
}

pub fn abandon_vote_cooldown(state: &mut LuaState) -> LuaResult<u32> {
    let values = super::borrow_state(state)?
        .scenario_observations
        .group_activity
        .abandon_vote_cooldown
        .as_ref()
        .map(|vote| (vote.duration_seconds, vote.time_left_seconds));
    let Some((duration, remaining)) = values.filter(|(_, remaining)| *remaining > 0.0) else {
        return Ok(0);
    };
    state.push(Val::Num(duration));
    state.push(Val::Num(remaining));
    Ok(2)
}
