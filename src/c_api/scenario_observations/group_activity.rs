use super::project;
use super::{borrow_state_mut, read_input, register_methods};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

#[derive(Debug, Default, serde::Deserialize)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct GroupActivity {
    invitations_allowed: bool,
    delve_complete: bool,
    delve_in_progress: bool,
    abandon_vote_cooldown: Option<VoteCooldown>,
}

#[derive(Debug, serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct VoteCooldown {
    duration_seconds: f64,
    time_left_seconds: f64,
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
                ("GetInstanceAbandonVoteCooldownTime", abandon_vote_cooldown),
            ],
        )?;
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
