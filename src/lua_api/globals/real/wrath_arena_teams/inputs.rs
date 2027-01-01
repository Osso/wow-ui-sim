//! Host inputs: the arena teams of the player and an invitation from another team.
use super::model::{ArenaTeam, Banner, Games, Invitation, Member, TEAM_SIZES, slot_of_size};
use crate::lua_api::SimState;
use crate::lua_api::globals::channel_verbs::publish_system_line;
use crate::lua_api::globals::real::admin_fields as fields;
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::{borrow_state, borrow_state_mut, create_string};
use crate::lua_bridge::{FromStack, TableBuilder, stack_val};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val, runtime_error};

pub(crate) fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    builder
        .set_function("SetArenaTeam", set_arena_team)?
        .set_function("OfferArenaTeamInvite", offer_invitation)?
        .set_function("SignArenaCharter", sign_charter)
}

/// The row of the player in a team that he joins.
pub(super) fn own_member(sim: &SimState) -> Member {
    Member {
        name: sim.player.name.clone(),
        rank: 1,
        level: sim.player.level,
        class_index: sim.player.class_index,
        online: true,
        week: Games::default(),
        season: Games::default(),
        rating: 0,
    }
}

/// `A_Admin.SetArenaTeam(info)`: the player is a member of the team, so a row must have his name.
fn set_arena_team(state: &mut LuaState) -> LuaResult<u32> {
    const API: &str = "A_Admin.SetArenaTeam";
    let (size, team) = read_team(state, 1, API)?;
    let player = borrow_state(state)?.player.name.clone();
    if team.member(&player).is_none() {
        return Err(runtime_error(format!("{API}: {player} is no member")));
    }
    let mut sim = borrow_state_mut(state)?;
    sim.wrath_legacy.arena_teams.join(size, team);
    super::commands::team_changed(&mut sim);
    Ok(0)
}

/// `A_Admin.OfferArenaTeamInvite(inviter, info)`
fn offer_invitation(state: &mut LuaState) -> LuaResult<u32> {
    let inviter = String::from_stack(state, 1)?;
    let (size, team) = read_team(state, 2, "A_Admin.OfferArenaTeamInvite")?;
    let payload = [
        create_string(state, &inviter),
        create_string(state, &team.name),
    ];
    borrow_state_mut(state)?.wrath_legacy.arena_teams.invitation = Some(Invitation { size, team });
    dispatch_event_now(state, "ARENA_TEAM_INVITE_REQUEST", &payload)?;
    Ok(0)
}

/// `A_Admin.SignArenaCharter(size, member)`: another player signs the charter that the player carries.
fn sign_charter(state: &mut LuaState) -> LuaResult<u32> {
    const API: &str = "A_Admin.SignArenaCharter";
    let slot = slot_of_size(u32::from_stack(state, 1)?);
    let signer = read_member(state, stack_val(state, 2), API)?;
    let name = signer.name.clone();
    {
        let mut sim = borrow_state_mut(state)?;
        let charters = &mut sim.wrath_legacy.arena_teams.charters;
        let open = slot.and_then(|slot| {
            let charter = charters[slot].as_mut()?;
            (!charter.is_filled(TEAM_SIZES[slot])).then_some(charter)
        });
        let charter =
            open.ok_or_else(|| runtime_error(format!("{API}: no charter of that size is open")))?;
        charter.signers.push(signer);
    }
    publish_system_line(state, "ERR_PETITION_SIGNED_S", Some(&name))?;
    super::charter::refresh_open_charter(state)?;
    Ok(0)
}

/// `{size=, name=, rating=, rank=, played=, won=, seasonPlayed=, seasonWon=, members={...}}`; the first
/// member is the captain.
fn read_team(state: &mut LuaState, position: i32, api: &str) -> LuaResult<(u32, ArenaTeam)> {
    let table = match stack_val(state, position) {
        table @ Val::Table(_) => table,
        _ => return Err(runtime_error(format!("{api} expects an info table"))),
    };
    let size = fields::unsigned(state, table, api, "size")?;
    if !TEAM_SIZES.contains(&size) {
        return Err(runtime_error(format!("{api}: size must be 2, 3 or 5")));
    }
    let name = fields::string(state, table, api, "name")?;
    let members = fields::table_array(state, table, api, "members")?
        .into_iter()
        .map(|row| read_member(state, row, api))
        .collect::<LuaResult<Vec<_>>>()?;
    if members.is_empty() || members.len() > 2 * size as usize {
        return Err(runtime_error(format!(
            "{api}: a team has 1 to {} members",
            2 * size
        )));
    }
    let mut team = ArenaTeam::found(name, Banner::default(), members);
    team.rating = fields::unsigned(state, table, api, "rating")?;
    team.rank = fields::unsigned(state, table, api, "rank")?;
    (team.week, team.season) = read_games(state, table, api)?;
    Ok((size, team))
}

/// The games of the week and of the season.
fn read_games(state: &mut LuaState, table: Val, api: &str) -> LuaResult<(Games, Games)> {
    let week = Games {
        played: fields::unsigned(state, table, api, "played")?,
        won: fields::unsigned(state, table, api, "won")?,
    };
    let season = Games {
        played: fields::unsigned(state, table, api, "seasonPlayed")?,
        won: fields::unsigned(state, table, api, "seasonWon")?,
    };
    Ok((week, season))
}

fn read_member(state: &mut LuaState, row: Val, api: &str) -> LuaResult<Member> {
    let (week, season) = read_games(state, row, api)?;
    Ok(Member {
        name: fields::string(state, row, api, "name")?,
        rank: 1,
        level: fields::unsigned(state, row, api, "level")? as i32,
        class_index: fields::unsigned(state, row, api, "classID")? as i32,
        online: fields::boolean(state, row, api, "online")?,
        week,
        season,
        rating: fields::unsigned(state, row, api, "rating")?,
    })
}
