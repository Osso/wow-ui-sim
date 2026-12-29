use super::project;
use super::{borrow_state_mut, read_input, register_methods};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};
use std::collections::BTreeMap;

#[derive(Debug, Default, serde::Deserialize)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct GroupActivity {
    invitations_allowed: bool,
    delve_complete: bool,
    delve_in_progress: bool,
    abandon_vote_cooldown: Option<VoteCooldown>,
    nearby_creatures: BTreeMap<u32, Vec<CreaturePosition>>,
    #[cfg(modern_retail_api)]
    nearby_game_objects: BTreeMap<u32, Vec<CreaturePosition>>,
}

#[derive(Debug, serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct VoteCooldown {
    duration_seconds: f64,
    time_left_seconds: f64,
}

#[derive(Debug, Clone, Copy, serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct CreaturePosition {
    x: f64,
    y: f64,
    distance: f64,
}

pub(super) fn supply(state: &mut LuaState) -> LuaResult<u32> {
    let observation = read_input(state)?;
    borrow_state_mut(state)?
        .scenario_observations
        .group_activity = observation;
    Ok(0)
}

pub(super) fn register(state: &mut LuaState) -> LuaResult<()> {
    register_methods(
        state,
        "C_PartyInfo",
        &[
            // PartyInfoDocumentation.lua:35
            ("CanInvite", invitations_allowed),
            // PartyInfoDocumentation.lua:402
            ("IsDelveComplete", delve_complete),
        ],
    )?;
    use crate::client_profile::{ACTIVE, ClientProfile};
    if matches!(
        ACTIVE,
        ClientProfile::Retail | ClientProfile::Ptr | ClientProfile::WowForever
    ) {
        register_methods(
            state,
            "C_PartyInfo",
            &[
                ("IsDelveInProgress", delve_in_progress),
                ("DelveTeleportOut", teleport_out_of_delve),
                ("GetInstanceAbandonVoteCooldownTime", abandon_vote_cooldown),
            ],
        )?;
        crate::lua_api::globals::real::closest_unit_position::register(state)?;
        crate::lua_api::globals::real::closest_unit_position::register_game_object(state)?;
    }
    Ok(())
}

fn invitations_allowed(state: &mut LuaState) -> LuaResult<u32> {
    project(state, |o| Val::Bool(o.group_activity.invitations_allowed))
}

fn delve_complete(state: &mut LuaState) -> LuaResult<u32> {
    project(state, |o| Val::Bool(o.group_activity.delve_complete))
}

fn delve_in_progress(state: &mut LuaState) -> LuaResult<u32> {
    project(state, |o| {
        Val::Bool(o.group_activity.delve_in_progress && !o.group_activity.delve_complete)
    })
}

/// VERIFIED (clean-room 508-B): the call only asks the server. INFERRED from stock LFGUtil.lua:38:
/// the server moves the player out of a completed delve only, and the delve ends for the player.
/// UNKNOWN: the message of a refusal, so none is sent.
fn teleport_out_of_delve(state: &mut LuaState) -> LuaResult<u32> {
    let activity = &mut borrow_state_mut(state)?
        .scenario_observations
        .group_activity;
    if activity.delve_complete {
        activity.delve_complete = false;
        activity.delve_in_progress = false;
    }
    Ok(0)
}

fn abandon_vote_cooldown(state: &mut LuaState) -> LuaResult<u32> {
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

pub(crate) fn closest_creature_position(state: &LuaState, id: u32) -> LuaResult<Option<[f64; 3]>> {
    let sim = super::borrow_state(state)?;
    let closest = closest_position(
        sim.scenario_observations
            .group_activity
            .nearby_creatures
            .get(&id),
    );
    Ok(closest)
}

#[cfg(modern_retail_api)]
pub(crate) fn closest_game_object_position(
    state: &LuaState,
    id: u32,
) -> LuaResult<Option<[f64; 3]>> {
    let sim = super::borrow_state(state)?;
    let positions = sim
        .scenario_observations
        .group_activity
        .nearby_game_objects
        .get(&id);
    Ok(closest_position(positions))
}

fn closest_position(positions: Option<&Vec<CreaturePosition>>) -> Option<[f64; 3]> {
    positions.and_then(|positions| {
        positions
            .iter()
            .min_by(|a, b| a.distance.total_cmp(&b.distance))
            .map(|position| [position.x, position.y, position.distance])
    })
}
