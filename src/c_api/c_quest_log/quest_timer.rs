//! The quest timers that `A_Admin.SetQuestTimer` supplies.

use crate::c_api::helpers::read_untainted_signed32_argument;
use crate::lua_api::methods::{borrow_state, borrow_state_mut};
use crate::lua_bridge::{TableBuilder, stack_val};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val, runtime_error};
use std::time::Duration;

const SET_QUEST_TIMER_ERROR: &str =
    "A_Admin.SetQuestTimer: expected questID and nonnegative seconds or nil";

/// One timer supplied for the quest-timer consumers.
#[derive(Debug, Clone)]
pub struct QuestTimer {
    pub quest_id: i32,
    pub initial_seconds: f64,
    pub supplied_at: Duration,
}

pub(crate) fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    builder.set_function("SetQuestTimer", set_quest_timer)
}

fn set_quest_timer(state: &mut LuaState) -> LuaResult<u32> {
    let quest_id = read_untainted_signed32_argument(
        state,
        1,
        "A_Admin.SetQuestTimer",
        "questID must be a signed 32-bit number",
    )?;
    if quest_id <= 0 {
        return Err(runtime_error(SET_QUEST_TIMER_ERROR));
    }
    let timer = read_supplied_timer(state)?;
    let now = borrow_state(state)?.clock_elapsed();
    store_quest_timer(state, quest_id, timer, now)?;
    crate::lua_api::globals::state_backed_queries::dispatch_event_now(
        state,
        "QUEST_LOG_UPDATE",
        &[],
    )?;
    Ok(0)
}

fn store_quest_timer(
    state: &LuaState,
    quest_id: i32,
    seconds: Option<f64>,
    supplied_at: Duration,
) -> LuaResult<()> {
    let mut sim = borrow_state_mut(state)?;
    let timers = &mut sim.quest_log_entries.timers;
    if let Some(seconds) = seconds {
        if let Some(existing) = timers.iter_mut().find(|timer| timer.quest_id == quest_id) {
            existing.initial_seconds = seconds;
            existing.supplied_at = supplied_at;
        } else {
            timers.push(QuestTimer {
                quest_id,
                initial_seconds: seconds,
                supplied_at,
            });
        }
    } else {
        timers.retain(|timer| timer.quest_id != quest_id);
    }
    Ok(())
}

fn read_supplied_timer(state: &mut LuaState) -> LuaResult<Option<f64>> {
    let value = stack_val(state, 2);
    if matches!(value, Val::Nil) {
        return Ok(None);
    }
    read_timer_seconds(value).map(Some)
}

fn read_timer_seconds(value: Val) -> LuaResult<f64> {
    let Val::Num(seconds) = value else {
        return Err(runtime_error(SET_QUEST_TIMER_ERROR));
    };
    if !seconds.is_finite() || seconds < 0.0 || Duration::try_from_secs_f64(seconds).is_err() {
        return Err(runtime_error(SET_QUEST_TIMER_ERROR));
    }
    Ok(seconds)
}
