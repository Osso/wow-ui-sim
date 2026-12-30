//! The local name and team directories of the commentator, and the side swap. None has a gate
//! (VERIFIED: clean-room answer 511).
use super::history::{DirectoryEntry, NameEntry};
use crate::c_api::helpers::{register_methods, set_table_array};
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::{
    borrow_state, borrow_state_mut, create_string, create_table, table_set_static, val_to_string,
};
use crate::lua_bridge::{FromStack, stack_val};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val, runtime_error};

pub(super) fn register(state: &mut LuaState) -> LuaResult<()> {
    register_methods(
        state,
        "C_Commentator",
        &[
            ("AddPlayerOverrideName", add_override),
            ("RemovePlayerOverrideName", remove_override),
            ("RemoveAllOverrideNames", remove_all_overrides),
            ("GetAllPlayerOverrideNames", all_overrides),
            ("AssignPlayerToTeam", assign_player),
            ("AssignPlayersToTeam", assign_players),
            (
                "AssignPlayersToTeamInCurrentInstance",
                assign_current_instance,
            ),
            ("FindTeamNameInDirectory", find_team),
            ("FlushCommentatorHistory", flush_history),
            ("ResetSettings", reset_settings),
            ("AreTeamsSwapped", are_teams_swapped),
            ("SwapTeamSides", swap_team_sides),
        ],
    )
}

fn add_override(state: &mut LuaState) -> LuaResult<u32> {
    let (original_name, new_name) = <(String, String)>::from_stack(state, 1)?;
    {
        let mut sim = borrow_state_mut(state)?;
        let names = &mut sim.commentator_match.history.override_name_directory;
        names.retain(|entry| entry.original_name != original_name);
        names.push(NameEntry {
            original_name: original_name.clone(),
            new_name: new_name.clone(),
        });
    }
    announce_override(state, &original_name, Some(&new_name))
}

fn remove_override(state: &mut LuaState) -> LuaResult<u32> {
    let original_name = String::from_stack(state, 1)?;
    let is_removed = {
        let mut sim = borrow_state_mut(state)?;
        let names = &mut sim.commentator_match.history.override_name_directory;
        let count = names.len();
        names.retain(|entry| entry.original_name != original_name);
        names.len() != count
    };
    if is_removed {
        announce_override(state, &original_name, None)?;
    }
    Ok(0)
}

fn announce_override(
    state: &mut LuaState,
    original_name: &str,
    new_name: Option<&str>,
) -> LuaResult<u32> {
    let original = create_string(state, original_name);
    let new = new_name.map_or(Val::Nil, |name| create_string(state, name));
    dispatch_event_now(
        state,
        "COMMENTATOR_PLAYER_NAME_OVERRIDE_UPDATE",
        &[original, new],
    )?;
    Ok(0)
}

fn remove_all_overrides(state: &mut LuaState) -> LuaResult<u32> {
    borrow_state_mut(state)?
        .commentator_match
        .history
        .override_name_directory
        .clear();
    Ok(0)
}

fn all_overrides(state: &mut LuaState) -> LuaResult<u32> {
    let names: Vec<(String, String)> = borrow_state(state)?
        .commentator_match
        .history
        .override_name_directory
        .iter()
        .map(|entry| (entry.original_name.clone(), entry.new_name.clone()))
        .collect();
    let result = create_table(state);
    state.push(result);
    for (index, (original, new)) in names.iter().enumerate() {
        let row = create_table(state);
        set_table_array(state, result, index as i64 + 1, row);
        let original = create_string(state, original);
        table_set_static(state, row, "originalName", original);
        let new = create_string(state, new);
        table_set_static(state, row, "overrideName", new);
    }
    Ok(1)
}

fn assign_player(state: &mut LuaState) -> LuaResult<u32> {
    let (player, team) = <(String, String)>::from_stack(state, 1)?;
    assign_to_team(state, vec![player], team)
}

fn assign_players(state: &mut LuaState) -> LuaResult<u32> {
    let players = player_names(state)?;
    let team = String::from_stack(state, 2)?;
    assign_to_team(state, players, team)
}

/// The simulator has no team roster of a spectated instance, so no player is assigned.
fn assign_current_instance(state: &mut LuaState) -> LuaResult<u32> {
    <(f64, String)>::from_stack(state, 1)?;
    Ok(0)
}

/// Without a player there is no change and no event (INFERRED).
fn assign_to_team(state: &mut LuaState, players: Vec<String>, team: String) -> LuaResult<u32> {
    if players.is_empty() {
        return Ok(0);
    }
    {
        let mut sim = borrow_state_mut(state)?;
        let directory = &mut sim.commentator_match.history.team_directory;
        directory.retain(|entry| !players.contains(&entry.player_name));
        directory.extend(players.into_iter().map(|player_name| DirectoryEntry {
            player_name,
            team_name: team.clone(),
        }));
    }
    let team = create_string(state, &team);
    dispatch_event_now(state, "COMMENTATOR_TEAM_NAME_UPDATE", &[team])?;
    Ok(0)
}

fn player_names(state: &mut LuaState) -> LuaResult<Vec<String>> {
    let Val::Table(reference) = stack_val(state, 1) else {
        return Err(runtime_error("bad argument #1 (table expected)"));
    };
    let values: Vec<Val> = {
        let table = state.gc.tables.get(reference).expect("live argument");
        (1..=table.array_len())
            .map(|index| table.get(Val::Num(index as f64), &state.gc.string_arena))
            .collect()
    };
    Ok(values
        .into_iter()
        .filter_map(|value| val_to_string(state, value))
        .collect())
}

/// The team of the first player that has one.
fn find_team(state: &mut LuaState) -> LuaResult<u32> {
    let players = player_names(state)?;
    let team = {
        let sim = borrow_state(state)?;
        let directory = &sim.commentator_match.history.team_directory;
        players.iter().find_map(|player| {
            directory
                .iter()
                .find(|entry| entry.player_name == *player)
                .map(|entry| entry.team_name.clone())
        })
    };
    let value = team.map_or(Val::Nil, |team| create_string(state, &team));
    state.push(value);
    Ok(1)
}

fn flush_history(state: &mut LuaState) -> LuaResult<u32> {
    borrow_state_mut(state)?.commentator_match.history = Default::default();
    dispatch_event_now(state, "COMMENTATOR_HISTORY_FLUSHED", &[])?;
    Ok(0)
}

/// Only the event is proved; the settings keep their values.
fn reset_settings(state: &mut LuaState) -> LuaResult<u32> {
    dispatch_event_now(state, "COMMENTATOR_RESET_SETTINGS", &[])?;
    Ok(0)
}

fn are_teams_swapped(state: &mut LuaState) -> LuaResult<u32> {
    let is_swapped = borrow_state(state)?.commentator_match.teams_swapped;
    state.push(Val::Bool(is_swapped));
    Ok(1)
}

fn swap_team_sides(state: &mut LuaState) -> LuaResult<u32> {
    let is_swapped = {
        let mut sim = borrow_state_mut(state)?;
        let is_swapped = !sim.commentator_match.teams_swapped;
        sim.commentator_match.teams_swapped = is_swapped;
        is_swapped
    };
    dispatch_event_now(state, "COMMENTATOR_TEAMS_SWAPPED", &[Val::Bool(is_swapped)])?;
    Ok(0)
}
