//! INFERRED Retail, Forever and Wrath raid assignments for slash commands and unit menus.
use super::{active_group_member_index, canonical_raid_player, is_raid_group, set_global};
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::{borrow_state, borrow_state_mut};
use crate::lua_api::state::SimState;
use crate::lua_bridge::FromStack;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

pub(super) fn register(state: &mut LuaState) {
    set_global(state, "GetPartyAssignment", get_assignment);
    set_global(state, "SetPartyAssignment", set_assignment);
    set_global(state, "ClearPartyAssignment", clear_assignment);
}

fn roster_name(sim: &SimState, unit: &str) -> Option<String> {
    if canonical_raid_player(sim, unit) == "player" {
        return Some(sim.player.name.clone());
    }
    // Slash commands and unit menus also pass a member name.
    active_group_member_index(sim, unit)
        .or_else(|| {
            sim.party_members
                .iter()
                .position(|member| member.name == unit)
        })
        .map(|index| sim.party_members[index].name.clone())
}

fn assignment_key(state: &LuaState, sim: &SimState) -> LuaResult<Option<(String, String)>> {
    let assignment = String::from_stack(state, 1)?;
    let unit = String::from_stack(state, 2)?;
    if !is_raid_group(sim) || !matches!(assignment.as_str(), "MAINTANK" | "MAINASSIST") {
        return Ok(None);
    }
    Ok(roster_name(sim, &unit).map(|name| (assignment, name)))
}

fn get_assignment(state: &mut LuaState) -> LuaResult<u32> {
    let sim = borrow_state(state)?;
    let assigned =
        assignment_key(state, &sim)?.is_some_and(|key| sim.raid_assignments.contains(&key));
    drop(sim);
    state.push(Val::Bool(assigned));
    Ok(1)
}

fn change_assignment(state: &mut LuaState, assign: bool) -> LuaResult<u32> {
    let mut sim = borrow_state_mut(state)?;
    if sim.party_leader_index.is_some() {
        return Ok(0);
    }
    let Some(key) = assignment_key(state, &sim)? else {
        return Ok(0);
    };
    let changed = if assign {
        sim.raid_assignments.insert(key)
    } else {
        sim.raid_assignments.remove(&key)
    };
    drop(sim);
    if changed {
        dispatch_event_now(state, "GROUP_ROSTER_UPDATE", &[])?;
    }
    Ok(0)
}

fn set_assignment(state: &mut LuaState) -> LuaResult<u32> {
    change_assignment(state, true)
}

fn clear_assignment(state: &mut LuaState) -> LuaResult<u32> {
    change_assignment(state, false)
}
