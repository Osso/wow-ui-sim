//! The quest-watch list and the log header of Mists, Era and Anniversary
//! (docs/specs/classic-quest-rewards.md).

use super::{SurfaceFn, handlers::selected_quest_id};
use crate::c_api::c_quest_log::quest_at_log_index;
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::{borrow_state, borrow_state_mut};
use crate::lua_api::sim_substates::QuestLogState;
use crate::lua_bridge::FromStack;
use rilua::{LuaResult, Val, vm::state::LuaState};

/// Globals that take a quest log row, in place of the no-ops of other clients.
pub(super) const GLOBALS: &[(&str, SurfaceFn)] = &[
    ("AddQuestWatch", add_quest_watch),
    ("RemoveQuestWatch", remove_quest_watch),
    ("CollapseQuestHeader", collapse_quest_header),
    ("ExpandQuestHeader", expand_quest_header),
];

fn add_quest_watch(state: &mut LuaState) -> LuaResult<u32> {
    let quest_id = row_quest_id(state)?;
    set_watched(state, quest_id, true)
}

fn remove_quest_watch(state: &mut LuaState) -> LuaResult<u32> {
    let quest_id = row_quest_id(state)?;
    set_watched(state, quest_id, false)
}

/// `C_QuestLog.AddQuestWatch(questID)`.
pub(super) fn add_watch_by_id(state: &mut LuaState) -> LuaResult<u32> {
    let quest_id = i32::from_stack(state, 1)?;
    set_watched(state, quest_id, true)
}

/// `C_QuestLog.RemoveQuestWatch(questID)`.
pub(super) fn remove_watch_by_id(state: &mut LuaState) -> LuaResult<u32> {
    let quest_id = i32::from_stack(state, 1)?;
    set_watched(state, quest_id, false)
}

/// The quest of the row argument, or without one the selected quest. 0 is none.
fn row_quest_id(state: &LuaState) -> LuaResult<i32> {
    let Some(row) = Option::<i32>::from_stack(state, 1)? else {
        return selected_quest_id(state);
    };
    let sim = borrow_state(state)?;
    let quest = quest_at_log_index(&sim.quest_log_entries, row);
    Ok(quest.map_or(0, |quest| quest.quest_id))
}

fn set_watched(state: &mut LuaState, quest_id: i32, watched: bool) -> LuaResult<u32> {
    let changed = change_watch(
        &mut borrow_state_mut(state)?.quest_log_entries,
        quest_id,
        watched,
    );
    if changed {
        let args = [Val::Num(f64::from(quest_id)), Val::Bool(watched)];
        dispatch_event_now(state, "QUEST_WATCH_LIST_CHANGED", &args)?;
    }
    Ok(0)
}

/// Only a quest of the log can be watched. Returns whether the list changed.
fn change_watch(log: &mut QuestLogState, quest_id: i32, watched: bool) -> bool {
    let in_log = log.entries.iter().any(|quest| quest.quest_id == quest_id);
    if !in_log || log.manual_watch_ids.contains(&quest_id) == watched {
        return false;
    }
    if watched {
        log.manual_watch_ids.push(quest_id);
    } else {
        log.manual_watch_ids.retain(|id| *id != quest_id);
    }
    true
}

/// The log has one zone header, after the campaign headers.
fn zone_header_row(log: &QuestLogState) -> i32 {
    log.campaign_headers.visible_count() as i32 + 1
}

fn collapse_quest_header(state: &mut LuaState) -> LuaResult<u32> {
    set_collapsed(state, true)
}

fn expand_quest_header(state: &mut LuaState) -> LuaResult<u32> {
    set_collapsed(state, false)
}

/// Row 0 names every header.
fn set_collapsed(state: &mut LuaState, collapsed: bool) -> LuaResult<u32> {
    let row = Option::<i32>::from_stack(state, 1)?.unwrap_or(0);
    {
        let mut sim = borrow_state_mut(state)?;
        let log = &mut sim.quest_log_entries;
        if row != 0 && row != zone_header_row(log) {
            return Ok(0);
        }
        log.quests_collapsed = collapsed;
    }
    dispatch_event_now(state, "QUEST_LOG_UPDATE", &[])?;
    Ok(0)
}

/// `GetQuestSortIndex(row)`: the header row of a quest row. The Mists tracker
/// expands it before it opens the quest (`Wrath/WatchFrame.lua:179`).
pub(super) fn get_quest_sort_index(state: &mut LuaState) -> LuaResult<u32> {
    let row = Option::<i32>::from_stack(state, 1)?.unwrap_or(0);
    let header = {
        let sim = borrow_state(state)?;
        let log = &sim.quest_log_entries;
        quest_at_log_index(log, row).map(|_| zone_header_row(log))
    };
    state.push(header.map_or(Val::Nil, |header| Val::Num(f64::from(header))));
    Ok(1)
}
