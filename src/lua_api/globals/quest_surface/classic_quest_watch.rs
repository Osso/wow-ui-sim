//! The quest-watch list, the log header and the quest tag of Mists, Era and Anniversary
//! (docs/specs/classic-quest-rewards.md).

use super::SurfaceFn;
use super::handlers::{quest_title_for_id, quest_type_of, selected_quest_id};
use super::legacy_globals::get_quest_log_leaderboard;
use crate::c_api::c_quest_log::quest_at_log_index;
use crate::c_api::number_argument::{NumberKind, read_usage_number};
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::{borrow_state, borrow_state_mut, create_string};
use crate::lua_api::sim_substates::QuestLogState;
use crate::lua_bridge::FromStack;
use rilua::{LuaResult, Val, vm::state::LuaState};

/// Globals that take a quest log row, in place of the no-ops of other clients.
pub(super) const GLOBALS: &[(&str, SurfaceFn)] = &[
    ("AddQuestWatch", add_quest_watch),
    ("RemoveQuestWatch", remove_quest_watch),
    ("CollapseQuestHeader", collapse_quest_header),
    ("ExpandQuestHeader", expand_quest_header),
    // The objective by its index in the map area. INFERRED: the area of a quest has all its
    // objectives in the order of the log.
    ("GetQuestPOILeaderBoard", get_quest_log_leaderboard),
    ("GetQuestTagInfo", quest_tag),
];

/// `C_QuestLog.GetQuestInfo(questID)`: the title, nil for a quest that the client does not know.
pub(super) fn quest_title(state: &mut LuaState) -> LuaResult<u32> {
    let quest_id = i32::from_stack(state, 1)?;
    let Some(title) = quest_title_for_id(state, quest_id)? else {
        return Ok(0);
    };
    let title = create_string(state, &title);
    state.push(title);
    Ok(1)
}

/// `GetQuestTagInfo(questID)`: `tagID, tagName`, nothing for a quest without a tag or an unknown
/// quest (VERIFIED on Mists, answer 551). The client gives five more values for some tag types:
/// UNKNOWN which, and no classic client has a world quest.
fn quest_tag(state: &mut LuaState) -> LuaResult<u32> {
    let usage = "Usage: GetQuestTagInfo(questID)";
    let quest_id = read_usage_number(state, 1, NumberKind::Int32, usage)? as i32;
    let tag_id = quest_type_of(&borrow_state(state)?.quest_log_entries, quest_id);
    let Some((tag_id, name)) = tag_id.and_then(|id| Some((id, tag_name(id)?))) else {
        return Ok(0);
    };
    let name = create_string(state, name);
    state.push(Val::Num(f64::from(tag_id)));
    state.push(name);
    Ok(2)
}

/// The tags of `Enum.QuestTag`. INFERRED: the English names of the client table.
fn tag_name(tag_id: i32) -> Option<&'static str> {
    Some(match tag_id {
        1 => "Group",
        41 => "PvP",
        62 => "Raid",
        81 => "Dungeon",
        83 => "Legendary",
        85 => "Heroic",
        88 => "Raid (10)",
        89 => "Raid (25)",
        98 => "Scenario",
        102 => "Account",
        _ => return None,
    })
}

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
