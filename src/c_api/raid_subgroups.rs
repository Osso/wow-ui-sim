//! INFERRED local raid membership changes consumed by the original Raid UI.
use crate::lua_api::globals::group_queries::relationships::{is_group_assistant, is_group_leader};
use crate::lua_api::globals::real::protected_globals::refused_inside;
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::globals::unit_api::is_raid_group;
use crate::lua_api::methods::borrow_state_mut;
use crate::lua_api::state::SimState;
use crate::lua_bridge::FromStack;
use rilua::{LuaApiMut, LuaResult, vm::state::LuaState};

// Raid UI NUM_RAID_GROUPS and MEMBERS_PER_RAID_GROUP.
const GROUPS: u32 = 8;
const CAPACITY: usize = 5;

pub(crate) fn register(lua: &mut rilua::Lua) -> LuaResult<()> {
    LuaApiMut::register_function(lua, "SetRaidSubgroup", set_subgroup)?;
    LuaApiMut::register_function(lua, "SwapRaidSubgroup", swap_subgroup)
}

fn authorized(sim: &SimState) -> bool {
    is_raid_group(sim) && (is_group_leader(sim, "player") || is_group_assistant(sim, "player"))
}

fn subgroup(sim: &SimState, row: usize) -> Option<u8> {
    if row == 1 {
        return Some(sim.player_raid_subgroup.unwrap_or(1));
    }
    let member = sim.party_members.get(row.checked_sub(2)?)?;
    Some(
        member
            .raid_subgroup
            .unwrap_or(((row - 1) / CAPACITY + 1) as u8),
    )
}

fn assign(sim: &mut SimState, row: usize, group: u8) {
    if row == 1 {
        sim.player_raid_subgroup = Some(group);
    } else {
        sim.party_members[row - 2].raid_subgroup = Some(group);
    }
}

fn set_subgroup(state: &mut LuaState) -> LuaResult<u32> {
    let row = u32::from_stack(state, 1)? as usize;
    let group = u32::from_stack(state, 2)?;
    if refused_inside(state, "SetRaidSubgroup")? {
        return Ok(0);
    }
    if move_member(&mut *borrow_state_mut(state)?, row, group) {
        dispatch_event_now(state, "GROUP_ROSTER_UPDATE", &[])?;
    }
    Ok(0)
}

fn move_member(sim: &mut SimState, row: usize, group: u32) -> bool {
    if !authorized(sim) || !(1..=GROUPS).contains(&group) {
        return false;
    }
    let group = group as u8;
    let Some(old) = subgroup(sim, row) else {
        return false;
    };
    let members = (1..=sim.party_members.len() + 1)
        .filter(|&row| subgroup(sim, row) == Some(group))
        .count();
    if old == group || members >= CAPACITY {
        return false;
    }
    assign(sim, row, group);
    true
}

fn swap_subgroup(state: &mut LuaState) -> LuaResult<u32> {
    let first = u32::from_stack(state, 1)? as usize;
    let second = u32::from_stack(state, 2)? as usize;
    if refused_inside(state, "SwapRaidSubgroup")? {
        return Ok(0);
    }
    if swap_members(&mut *borrow_state_mut(state)?, first, second) {
        dispatch_event_now(state, "GROUP_ROSTER_UPDATE", &[])?;
    }
    Ok(0)
}

fn swap_members(sim: &mut SimState, first: usize, second: usize) -> bool {
    if !authorized(sim) {
        return false;
    }
    let (Some(a), Some(b)) = (subgroup(sim, first), subgroup(sim, second)) else {
        return false;
    };
    if a == b {
        return false;
    }
    assign(sim, first, b);
    assign(sim, second, a);
    true
}
