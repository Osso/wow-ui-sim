//! Wrath quest timers over the supplied `QuestLogState` countdowns.
//!
//! INFERRED: seconds that remain are `initial - elapsed`, not below zero, in log order.

use super::quest_log::{push_number, row_argument, selected_quest};
use crate::lua_api::methods::borrow_state;
use crate::lua_api::state::SimState;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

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

pub(super) fn get_quest_timers(state: &mut LuaState) -> LuaResult<u32> {
    let timers = timed_quests(&*borrow_state(state)?);
    for (_, seconds) in &timers {
        state.push(Val::Num(*seconds));
    }
    Ok(timers.len() as u32)
}

pub(super) fn get_quest_index_for_timer(state: &mut LuaState) -> LuaResult<u32> {
    let index = row_argument(state, 1)?.wrapping_sub(1);
    let row = {
        let sim = borrow_state(state)?;
        timed_quests(&sim)
            .get(index)
            .and_then(|(quest_id, _)| sim.quest_log_entries.wrath_row_of(*quest_id))
    };
    push_number(state, row.unwrap_or(0) as f64)
}

/// Seconds left on the selected quest; nil when it has no timer.
pub(super) fn get_quest_log_time_left(state: &mut LuaState) -> LuaResult<u32> {
    let left = {
        let sim = borrow_state(state)?;
        selected_quest(&sim).and_then(|entry| seconds_left(&sim, entry.quest_id))
    };
    state.push(left.map_or(Val::Nil, Val::Num));
    Ok(1)
}
