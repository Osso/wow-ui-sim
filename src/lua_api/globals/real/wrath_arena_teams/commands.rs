//! What the player does with his arena teams. The server answers are INFERRED: the lines come from the
//! `ERR_ARENA_TEAM_*` strings, and a changed team sends `ARENA_TEAM_UPDATE` and a roster update.
use super::inputs::own_member;
use super::integer_argument;
use super::model::{ArenaTeam, ArenaTeams};
use crate::lua_api::SimState;
use crate::lua_api::globals::channel_verbs::publish_formatted_line;
use crate::lua_api::methods::{borrow_state, borrow_state_mut, create_string};
use crate::lua_bridge::FromStack;
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val};

pub(super) fn register(lua: &mut rilua::Lua) -> LuaResult<()> {
    LuaApiMut::register_function(lua, "AcceptArenaTeam", accept_invitation)?;
    LuaApiMut::register_function(lua, "DeclineArenaTeam", decline_invitation)?;
    LuaApiMut::register_function(lua, "ArenaTeamInviteByName", invite)?;
    LuaApiMut::register_function(lua, "ArenaTeamLeave", leave)?;
    LuaApiMut::register_function(lua, "ArenaTeamUninviteByName", uninvite)?;
    LuaApiMut::register_function(lua, "ArenaTeamSetLeaderByName", set_leader)?;
    LuaApiMut::register_function(lua, "ArenaTeamDisband", disband)
}

/// A line of the server: the name of a global string and the texts for its placeholders.
pub(super) struct Reply(pub(super) &'static str, pub(super) Vec<String>);

const NO_TEAM: Reply = Reply("ERR_ARENA_TEAM_PLAYER_NOT_IN_TEAM", Vec::new());
const NO_PERMISSION: Reply = Reply("ERR_ARENA_TEAM_PERMISSIONS", Vec::new());

/// Runs `command` with the teams and the name of the player, tells the windows about a change, and
/// prints the reply.
pub(super) fn run(
    state: &mut LuaState,
    command: impl FnOnce(&mut ArenaTeams, &str) -> Result<Reply, Reply>,
) -> LuaResult<u32> {
    let Reply(key, texts) = {
        let mut sim = borrow_state_mut(state)?;
        let player = sim.player.name.clone();
        match command(&mut sim.wrath_legacy.arena_teams, &player) {
            Ok(reply) => {
                team_changed(&mut sim);
                reply
            }
            Err(refusal) => refusal,
        }
    };
    let arguments: Vec<Val> = texts
        .iter()
        .map(|text| create_string(state, text))
        .collect();
    publish_formatted_line(state, "CHAT_MSG_SYSTEM", key, &arguments)?;
    Ok(0)
}

pub(super) fn team_changed(sim: &mut SimState) {
    super::queue_team_update(sim);
    super::queue_roster_update(sim, true);
}

/// The team of `slot`, if the player is its captain.
fn captains_team<'a>(
    teams: &'a mut ArenaTeams,
    slot: i64,
    player: &str,
) -> Result<&'a mut ArenaTeam, Reply> {
    let team = teams.get_mut(slot).ok_or(NO_TEAM)?;
    if team.is_captain(player) {
        Ok(team)
    } else {
        Err(NO_PERMISSION)
    }
}

/// The stored spelling of a member's name.
fn member_name(team: &ArenaTeam, name: &str) -> Result<String, Reply> {
    team.member(name)
        .map(|member| member.name.clone())
        .ok_or_else(|| {
            Reply(
                "ERR_ARENA_TEAM_PLAYER_NOT_IN_TEAM_SS",
                vec![name.to_string(), team.name.clone()],
            )
        })
}

fn slot_and_name(state: &LuaState, usage: &str) -> LuaResult<(i64, String)> {
    Ok((
        integer_argument(state, 1, usage)?,
        String::from_stack(state, 2)?,
    ))
}

/// The other player answers on his client, so the team does not change.
fn invite(state: &mut LuaState) -> LuaResult<u32> {
    let (slot, name) = slot_and_name(state, "ArenaTeamInviteByName(index, name)")?;
    run(state, |teams, player| {
        let team = captains_team(teams, slot, player)?;
        Err(Reply(
            "ERR_ARENA_TEAM_INVITE_SS",
            vec![name, team.name.clone()],
        ))
    })
}

fn leave(state: &mut LuaState) -> LuaResult<u32> {
    let slot = integer_argument(state, 1, "ArenaTeamLeave(index)")?;
    run(state, |teams, player| {
        let (_, team) = teams.get(slot).ok_or(NO_TEAM)?;
        if team.is_captain(player) && team.members.len() > 1 {
            return Err(Reply("ERR_ARENA_TEAM_LEADER_LEAVE_S", Vec::new()));
        }
        let name = team.name.clone();
        teams.take(slot);
        Ok(Reply("ERR_ARENA_TEAM_QUIT_S", vec![name]))
    })
}

fn uninvite(state: &mut LuaState) -> LuaResult<u32> {
    let (slot, name) = slot_and_name(state, "ArenaTeamUninviteByName(index, name)")?;
    run(state, |teams, player| {
        let team = captains_team(teams, slot, player)?;
        let name = member_name(team, &name)?;
        if team.is_captain(&name) {
            return Err(Reply("ERR_ARENA_TEAM_LEADER_LEAVE_S", Vec::new()));
        }
        team.remove(&name);
        Ok(Reply(
            "ERR_ARENA_TEAM_REMOVE_SSS",
            vec![name, team.name.clone(), player.to_string()],
        ))
    })
}

fn set_leader(state: &mut LuaState) -> LuaResult<u32> {
    let (slot, name) = slot_and_name(state, "ArenaTeamSetLeaderByName(index, name)")?;
    run(state, |teams, player| {
        let team = captains_team(teams, slot, player)?;
        let name = member_name(team, &name)?;
        let reply = Reply(
            "ERR_ARENA_TEAM_LEADER_CHANGED_SSS",
            vec![player.to_string(), name.clone(), team.name.clone()],
        );
        if team.promote(&name) {
            Ok(reply)
        } else {
            Err(Reply(
                "ERR_ARENA_TEAM_LEADER_IS_SS",
                vec![name, team.name.clone()],
            ))
        }
    })
}

fn disband(state: &mut LuaState) -> LuaResult<u32> {
    let slot = integer_argument(state, 1, "ArenaTeamDisband(index)")?;
    run(state, |teams, player| {
        let name = captains_team(teams, slot, player)?.name.clone();
        teams.take(slot);
        Ok(Reply(
            "ERR_ARENA_TEAM_DISBANDED_S",
            vec![player.to_string(), name],
        ))
    })
}

/// The player becomes the last member of the team that invited him.
fn accept_invitation(state: &mut LuaState) -> LuaResult<u32> {
    let own_row = own_member(&*borrow_state(state)?);
    let mut sim = borrow_state_mut(state)?;
    let teams = &mut sim.wrath_legacy.arena_teams;
    if let Some(mut invitation) = teams.invitation.take() {
        invitation.team.members.push(own_row);
        teams.join(invitation.size, invitation.team);
        team_changed(&mut sim);
    }
    Ok(0)
}

fn decline_invitation(state: &mut LuaState) -> LuaResult<u32> {
    borrow_state_mut(state)?.wrath_legacy.arena_teams.invitation = None;
    Ok(0)
}
