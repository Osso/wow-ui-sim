//! Readers of the arena teams.
use super::integer_argument;
use super::model::{ArenaTeam, Color, Column, Member};
use crate::lua_api::game_data::class_info_by_index;
use crate::lua_api::methods::{borrow_state, borrow_state_mut, create_string};
use crate::lua_bridge::{FromStack, stack_val};
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val};

pub(super) fn register(lua: &mut rilua::Lua) -> LuaResult<()> {
    LuaApiMut::register_function(lua, "GetArenaTeam", get_arena_team)?;
    LuaApiMut::register_function(lua, "GetNumArenaTeamMembers", get_num_members)?;
    LuaApiMut::register_function(lua, "GetArenaTeamRosterInfo", get_roster_info)?;
    LuaApiMut::register_function(lua, "GetArenaTeamRosterSelection", get_selection)?;
    LuaApiMut::register_function(lua, "SetArenaTeamRosterSelection", set_selection)?;
    LuaApiMut::register_function(lua, "ArenaTeamRoster", request_roster)?;
    LuaApiMut::register_function(lua, "CloseArenaTeamRoster", close_roster)?;
    LuaApiMut::register_function(lua, "SortArenaTeamRoster", sort_roster)?;
    LuaApiMut::register_function(lua, "IsArenaTeamCaptain", is_captain)
}

fn push_all(state: &mut LuaState, values: &[Val]) -> LuaResult<u32> {
    for value in values {
        state.push(*value);
    }
    Ok(values.len() as u32)
}

fn flag_value(flag: bool) -> Val {
    if flag { Val::Num(1.0) } else { Val::Nil }
}

fn count(number: u32) -> Val {
    Val::Num(f64::from(number))
}

/// The 22 values in the order of `PVPFrame.lua:128`. The numbers of the player come from his row.
fn get_arena_team(state: &mut LuaState) -> LuaResult<u32> {
    let slot = integer_argument(state, 1, "GetArenaTeam(index)")?;
    let found = {
        let sim = borrow_state(state)?;
        let team = sim.wrath_legacy.arena_teams.get(slot);
        team.map(|(size, team)| (size, team.clone(), team.member(&sim.player.name).cloned()))
    };
    let Some((size, team, own_row)) = found else {
        return push_all(state, &[Val::Nil]);
    };
    let name = create_string(state, &team.name);
    push_all(state, &[name, count(size)])?;
    push_all(state, &team_numbers(&team, own_row.as_ref()))?;
    push_all(state, &banner_values(&team))?;
    Ok(22)
}

fn team_numbers(team: &ArenaTeam, own_row: Option<&Member>) -> [Val; 9] {
    let (week, season, rating) = own_row.map_or((0, 0, 0), |row| {
        (row.week.played, row.season.played, row.rating)
    });
    [
        team.rating,
        team.week.played,
        team.week.won,
        team.season.played,
        team.season.won,
        week,
        season,
        team.rank,
        rating,
    ]
    .map(count)
}

fn banner_values(team: &ArenaTeam) -> [Val; 11] {
    let banner = &team.banner;
    let rgb = |color: Color| [color.r, color.g, color.b].map(Val::Num);
    let [r, g, b] = rgb(banner.background);
    let [emblem_r, emblem_g, emblem_b] = rgb(banner.emblem_color);
    let [border_r, border_g, border_b] = rgb(banner.border_color);
    let emblem = Val::Num(f64::from(banner.emblem));
    let border = Val::Num(f64::from(banner.border));
    [
        r, g, b, emblem, emblem_r, emblem_g, emblem_b, border, border_r, border_g, border_b,
    ]
}

/// `GetNumArenaTeamMembers(index, includeOffline)`
fn get_num_members(state: &mut LuaState) -> LuaResult<u32> {
    let slot = integer_argument(state, 1, "GetNumArenaTeamMembers(index)")?;
    let include_offline = stack_val(state, 2).is_truthy();
    let number = {
        let sim = borrow_state(state)?;
        let team = sim.wrath_legacy.arena_teams.get(slot);
        team.map_or(0, |(_, team)| {
            let listed = |member: &&Member| include_offline || member.online;
            team.members.iter().filter(listed).count()
        })
    };
    push_all(state, &[Val::Num(number as f64)])
}

/// Name, rank, level, class, online, games and wins of the week and of the season, rating.
fn get_roster_info(state: &mut LuaState) -> LuaResult<u32> {
    const USAGE: &str = "GetArenaTeamRosterInfo(index, memberIndex)";
    let slot = integer_argument(state, 1, USAGE)?;
    let row = integer_argument(state, 2, USAGE)?;
    let member = {
        let sim = borrow_state(state)?;
        let team = sim.wrath_legacy.arena_teams.get(slot);
        let index = usize::try_from(row - 1).ok();
        team.zip(index)
            .and_then(|((_, team), index)| team.members.get(index).cloned())
    };
    let Some(member) = member else {
        return push_all(state, &[Val::Nil]);
    };
    let name = create_string(state, &member.name);
    let class = create_string(state, class_info_by_index(member.class_index).0);
    let level = Val::Num(f64::from(member.level));
    push_all(
        state,
        &[
            name,
            count(member.rank),
            level,
            class,
            flag_value(member.online),
            count(member.week.played),
            count(member.week.won),
            count(member.season.played),
            count(member.season.won),
            count(member.rating),
        ],
    )
}

fn get_selection(state: &mut LuaState) -> LuaResult<u32> {
    let slot = integer_argument(state, 1, "GetArenaTeamRosterSelection(index)")?;
    let selection = {
        let sim = borrow_state(state)?;
        let team = sim.wrath_legacy.arena_teams.get(slot);
        team.map_or(0, |(_, team)| team.selection)
    };
    push_all(state, &[Val::Num(selection as f64)])
}

/// A row that does not exist clears the selection (INFERRED).
fn set_selection(state: &mut LuaState) -> LuaResult<u32> {
    const USAGE: &str = "SetArenaTeamRosterSelection(index, memberIndex)";
    let slot = integer_argument(state, 1, USAGE)?;
    let row = integer_argument(state, 2, USAGE)?;
    let mut sim = borrow_state_mut(state)?;
    if let Some(team) = sim.wrath_legacy.arena_teams.get_mut(slot) {
        let known = usize::try_from(row)
            .ok()
            .filter(|row| *row <= team.members.len());
        team.selection = known.unwrap_or(0);
    }
    Ok(0)
}

/// Asks the server for the roster. Without a team nothing happens.
fn request_roster(state: &mut LuaState) -> LuaResult<u32> {
    let slot = integer_argument(state, 1, "ArenaTeamRoster(team)")?;
    let mut sim = borrow_state_mut(state)?;
    if sim.wrath_legacy.arena_teams.get(slot).is_some() {
        sim.wrath_legacy.arena_teams.open_roster = Some(slot);
        super::queue_roster_update(&mut sim, false);
    }
    Ok(0)
}

fn close_roster(state: &mut LuaState) -> LuaResult<u32> {
    borrow_state_mut(state)?
        .wrath_legacy
        .arena_teams
        .open_roster = None;
    Ok(0)
}

/// Sorts the open roster. INFERRED: an unknown column changes nothing.
fn sort_roster(state: &mut LuaState) -> LuaResult<u32> {
    let column = Column::parse(&String::from_stack(state, 1)?);
    let mut sim = borrow_state_mut(state)?;
    let teams = &mut sim.wrath_legacy.arena_teams;
    let team = teams.open_roster.and_then(|slot| teams.get_mut(slot));
    if let (Some(column), Some(team)) = (column, team) {
        team.sort(column);
        super::queue_roster_update(&mut sim, false);
    }
    Ok(0)
}

fn is_captain(state: &mut LuaState) -> LuaResult<u32> {
    let slot = integer_argument(state, 1, "IsArenaTeamCaptain(index)")?;
    let captain = {
        let sim = borrow_state(state)?;
        let team = sim.wrath_legacy.arena_teams.get(slot);
        team.is_some_and(|(_, team)| team.is_captain(&sim.player.name))
    };
    push_all(state, &[flag_value(captain)])
}
