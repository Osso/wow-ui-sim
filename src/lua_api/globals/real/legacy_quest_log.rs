//! Quest timers and the order of the watched quests on Wrath, Mists, Era and Anniversary, over the
//! supplied `QuestLogState` (docs/specs/classic-skills-quest-timers.md).
//!
//! INFERRED: seconds that remain are `initial - elapsed`, not below zero, in log order.

use crate::lua_api::methods::{borrow_state, borrow_state_mut};
use crate::lua_api::sim_substates::QuestLogState;
use crate::lua_api::state::SimState;
use crate::lua_bridge::FromStack;
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val};

pub(crate) fn register_all(lua: &mut rilua::Lua) -> crate::Result<()> {
    LuaApiMut::register_function(lua, "GetQuestTimers", get_quest_timers)?;
    LuaApiMut::register_function(lua, "GetQuestIndexForTimer", get_quest_index_for_timer)?;
    LuaApiMut::register_function(lua, "GetQuestLogTimeLeft", get_quest_log_time_left)?;
    LuaApiMut::register_function(lua, "ShiftQuestWatches", shift_quest_watches)?;
    Ok(())
}

fn seconds_left(sim: &SimState, quest_id: i32) -> Option<f64> {
    let timer = sim
        .quest_log_entries
        .timers
        .iter()
        .find(|timer| timer.quest_id == quest_id)
        .filter(|timer| timer.initial_seconds > 0.0)?;
    let deadline = timer.supplied_at.as_secs_f64() + timer.initial_seconds;
    Some((deadline - sim.clock_elapsed().as_secs_f64()).max(0.0))
}

/// Active timed quests in log order.
fn timed_quests(sim: &SimState) -> Vec<(i32, f64)> {
    sim.quest_log_entries
        .entries
        .iter()
        .filter_map(|entry| Some((entry.quest_id, seconds_left(sim, entry.quest_id)?)))
        .collect()
}

fn get_quest_timers(state: &mut LuaState) -> LuaResult<u32> {
    let timers = timed_quests(&*borrow_state(state)?);
    for (_, seconds) in &timers {
        state.push(Val::Num(*seconds));
    }
    Ok(timers.len() as u32)
}

/// Zero-based index of a one-based argument; no list has the index of an absent one.
fn index_argument(state: &LuaState, argument: i32) -> LuaResult<usize> {
    let number = Option::<f64>::from_stack(state, argument)?.unwrap_or(0.0) as usize;
    Ok(number.wrapping_sub(1))
}

fn row_of(log: &QuestLogState, quest_id: i32) -> Option<usize> {
    #[cfg(feature = "client-wrath")]
    return log.wrath_row_of(quest_id);
    #[cfg(classic_client_api)]
    crate::c_api::c_quest_log::quest_log_row(log, quest_id)
}

fn get_quest_index_for_timer(state: &mut LuaState) -> LuaResult<u32> {
    let index = index_argument(state, 1)?;
    let row = {
        let sim = borrow_state(state)?;
        timed_quests(&sim)
            .get(index)
            .and_then(|(quest_id, _)| row_of(&sim.quest_log_entries, *quest_id))
    };
    state.push(Val::Num(row.unwrap_or(0) as f64));
    Ok(1)
}

/// Seconds left on the selected quest; nil when it has no timer.
fn get_quest_log_time_left(state: &mut LuaState) -> LuaResult<u32> {
    let left = {
        let sim = borrow_state(state)?;
        let selected = sim.selected_quest_log_id;
        timed_quests(&sim)
            .into_iter()
            .find(|(quest_id, _)| Some(*quest_id as u32) == selected)
    };
    state.push(left.map_or(Val::Nil, |(_, seconds)| Val::Num(seconds)));
    Ok(1)
}

/// `ShiftQuestWatches(from, to)`: moves one watched quest. The caller draws its list again.
fn shift_quest_watches(state: &mut LuaState) -> LuaResult<u32> {
    let from = index_argument(state, 1)?;
    let to = index_argument(state, 2)?;
    let mut sim = borrow_state_mut(state)?;
    let watches = &mut sim.quest_log_entries.manual_watch_ids;
    if from < watches.len() && to < watches.len() {
        let moved = watches.remove(from);
        watches.insert(to, moved);
    }
    Ok(0)
}
