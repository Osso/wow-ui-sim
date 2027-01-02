//! Old group finder globals of every client except Wrath that no stock file calls.
//!
//! Evidence: clean-room answer 651b. The Raid Browser and the flexible raids are gone, so their
//! lists are empty: the calls check their arguments and give what the client gives for no entry.

use crate::c_api::helpers::{argument_table, checked, usage_number, usage_text};
use crate::lua_api::globals::battlefield_lfg_probes::scenario_dungeons;
use crate::lua_api::globals::group_queries::active_party_count;
use crate::lua_api::methods::borrow_state;
use crate::lua_bridge::stack_val;
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, RustFn, Val};
use sim_base::lua_api::globals::real::usage_errors::plain_usage_error;

const FUNCTIONS: &[(&str, RustFn)] = &[
    ("GetBestFlexRaidChoice", checked::<()>),
    ("GetFlexRaidDungeonInfo", |state| {
        one_number(state, "Usage: GetFlexRaidDungeonInfo(index)")
    }),
    ("GetNumFlexRaidDungeons", |state| push_zeros(state, 1)),
    // The simulator has no reward cap records.
    ("GetLFGDungeonRewardCapBarInfo", |state| {
        one_number(state, "Usage: GetLFGDungeonRewardCapBarInfo(dungeonID)")
    }),
    // The supplied role check has a number of members, but no member rows.
    ("GetLFGRoleUpdateMember", |state| {
        one_number(state, "Usage: GetLFGRoleUpdateMember(index)")
    }),
    ("GetLFRChoiceOrder", raid_browser_order),
    ("GetNumScenarios", scenario_count),
    ("IsInScenarioGroup", is_in_scenario_group),
    ("RefreshLFGList", checked::<()>),
    ("SearchLFGGetEncounterResults", |state| {
        two_numbers(
            state,
            "Usage: SearchLFGGetEncounterResults(index, encounter)",
        )
    }),
    ("SearchLFGGetJoinedID", no_values),
    ("SearchLFGGetNumResults", |state| push_zeros(state, 2)),
    ("SearchLFGGetPartyResults", no_values),
    ("SearchLFGGetResults", no_values),
    ("SearchLFGJoin", |state| {
        two_numbers(state, "Usage: SearchLFGJoin(typeID, lfgID)")
    }),
    ("SearchLFGLeave", no_values),
    ("SearchLFGSort", |state| {
        usage_text(state, 1, "Usage: SearchLFGSort(sortType)")?;
        Ok(0)
    }),
    // The client reads the text and discards it.
    ("SetLFGComment", no_values),
];

pub fn register(lua: &mut rilua::Lua) -> LuaResult<()> {
    FUNCTIONS
        .iter()
        .try_for_each(|&(name, function)| LuaApiMut::register_function(lua, name, function))
}

fn no_values(_state: &mut LuaState) -> LuaResult<u32> {
    Ok(0)
}

fn one_number(state: &mut LuaState, usage: &str) -> LuaResult<u32> {
    usage_number(state, 1, usage)?;
    Ok(0)
}

fn two_numbers(state: &mut LuaState, usage: &str) -> LuaResult<u32> {
    usage_number(state, 1, usage)?;
    usage_number(state, 2, usage)?;
    Ok(0)
}

fn push_zeros(state: &mut LuaState, count: u32) -> LuaResult<u32> {
    for _ in 0..count {
        state.push(Val::Num(0.0));
    }
    Ok(count)
}

fn raid_browser_order(state: &mut LuaState) -> LuaResult<u32> {
    if !matches!(stack_val(state, 1), Val::Nil | Val::Table(_)) {
        return Err(plain_usage_error(
            state,
            "Usage: GetLFRChoiceOrder([table])",
        ));
    }
    let order = argument_table(state, 1)?;
    state.push(order);
    Ok(1)
}

fn scenario_count(state: &mut LuaState) -> LuaResult<u32> {
    let count = scenario_dungeons(&*borrow_state(state)?, false).count();
    state.push(Val::Num(count as f64));
    Ok(1)
}

/// INFERRED: a group in a scenario. The simulator does not separate instance groups.
fn is_in_scenario_group(state: &mut LuaState) -> LuaResult<u32> {
    let grouped = active_party_count(state)? > 0;
    let in_scenario = borrow_state(state)?.scenario.in_scenario;
    state.push(Val::Bool(grouped && in_scenario));
    Ok(1)
}
