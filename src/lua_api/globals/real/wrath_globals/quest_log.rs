//! Wrath quest-log rows over `QuestLogState`: zone headers, selection and links.

use super::flag;
use crate::c_api::c_quest_log::unit_is_on_quest;
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::{borrow_state, borrow_state_mut, create_string, val_to_string};
use crate::lua_api::sim_substates::WrathRow;
use crate::lua_api::state::{QuestLogEntry, SimState};
use crate::lua_bridge::{FromStack, stack_val};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

/// One-based quest-log row argument; 0 when absent.
pub(super) fn row_argument(state: &LuaState, argument: i32) -> LuaResult<usize> {
    Ok(Option::<f64>::from_stack(state, argument)?.unwrap_or(0.0) as usize)
}

/// Quest at the row argument, or the selected quest when the argument is absent.
pub(super) fn quest_at_argument<'a>(
    state: &LuaState,
    sim: &'a SimState,
    argument: i32,
) -> LuaResult<Option<&'a QuestLogEntry>> {
    if Option::<f64>::from_stack(state, argument)?.is_none() {
        return Ok(selected_quest(sim));
    }
    let row = row_argument(state, argument)?;
    Ok(sim.quest_log_entries.wrath_quest_at(row))
}

pub(super) fn selected_quest(sim: &SimState) -> Option<&QuestLogEntry> {
    let id = sim.selected_quest_log_id?;
    sim.quest_log_entries
        .entries
        .iter()
        .find(|entry| entry.quest_id as u32 == id)
}

pub(super) fn push_text(state: &mut LuaState, text: &str) {
    let text = create_string(state, text);
    state.push(text);
}

pub(super) fn push_number(state: &mut LuaState, number: f64) -> LuaResult<u32> {
    state.push(Val::Num(number));
    Ok(1)
}

pub(super) fn get_num_quest_log_entries(state: &mut LuaState) -> LuaResult<u32> {
    let (rows, quests) = {
        let sim = borrow_state(state)?;
        let log = &sim.quest_log_entries;
        (log.wrath_rows().visible, log.entries.len())
    };
    state.push(Val::Num(rows as f64));
    state.push(Val::Num(quests as f64));
    Ok(2)
}

enum TitleRow {
    Header { zone: String, collapsed: bool },
    Quest(Box<QuestLogEntry>),
}

fn title_row(state: &LuaState, row: usize) -> LuaResult<Option<TitleRow>> {
    let sim = borrow_state(state)?;
    let rows = sim.quest_log_entries.wrath_rows().rows;
    let Some(row) = row.checked_sub(1).and_then(|index| rows.get(index)) else {
        return Ok(None);
    };
    Ok(Some(match row {
        WrathRow::Header { zone, collapsed } => TitleRow::Header {
            zone: (*zone).to_owned(),
            collapsed: *collapsed,
        },
        WrathRow::Quest(entry) => TitleRow::Quest(Box::new((*entry).clone())),
    }))
}

/// title, level, tag, group, isHeader, isCollapsed, isComplete, isDaily, questID, displayID.
pub(super) fn get_quest_log_title(state: &mut LuaState) -> LuaResult<u32> {
    let row = row_argument(state, 1)?;
    match title_row(state, row)? {
        Some(TitleRow::Header { zone, collapsed }) => push_header(state, &zone, collapsed),
        Some(TitleRow::Quest(entry)) => push_quest(state, &entry),
        None => {
            state.push(Val::Nil);
            Ok(1)
        }
    }
}

fn push_header(state: &mut LuaState, zone: &str, collapsed: bool) -> LuaResult<u32> {
    push_text(state, zone);
    for value in [
        Val::Num(0.0),
        Val::Nil,
        Val::Num(0.0),
        Val::Num(1.0),
        flag(collapsed),
        Val::Nil,
        Val::Nil,
        Val::Num(0.0),
        Val::Nil,
    ] {
        state.push(value);
    }
    Ok(10)
}

fn completion(entry: &QuestLogEntry) -> Val {
    if entry.is_failed {
        Val::Num(-1.0)
    } else {
        flag(entry.is_complete)
    }
}

fn push_quest(state: &mut LuaState, entry: &QuestLogEntry) -> LuaResult<u32> {
    push_text(state, &entry.title);
    state.push(Val::Num(f64::from(entry.level)));
    let tag = entry.wrath.tag.as_deref();
    let tag = tag.map_or(Val::Nil, |tag| create_string(state, tag));
    state.push(tag);
    let group = entry.suggested_group_size.filter(|size| *size > 0);
    for value in [
        group.map_or(Val::Nil, |size| Val::Num(f64::from(size))),
        Val::Nil,
        Val::Nil,
        completion(entry),
        flag(entry.wrath.is_daily),
        Val::Num(f64::from(entry.quest_id)),
        Val::Nil,
    ] {
        state.push(value);
    }
    Ok(10)
}

/// A header row keeps the selection, an unknown row clears it.
pub(super) fn select_quest_log_entry(state: &mut LuaState) -> LuaResult<u32> {
    let row = row_argument(state, 1)?;
    let mut sim = borrow_state_mut(state)?;
    let selected = match title_kind(&sim, row) {
        Some(Some(quest_id)) => u32::try_from(quest_id).ok(),
        Some(None) => return Ok(0),
        None => None,
    };
    sim.selected_quest_log_id = selected;
    Ok(0)
}

/// `Some(Some(id))` for a quest row, `Some(None)` for a header row.
fn title_kind(sim: &SimState, row: usize) -> Option<Option<i32>> {
    let rows = sim.quest_log_entries.wrath_rows().rows;
    match rows.get(row.checked_sub(1)?)? {
        WrathRow::Header { .. } => Some(None),
        WrathRow::Quest(entry) => Some(Some(entry.quest_id)),
    }
}

pub(super) fn get_quest_log_selection(state: &mut LuaState) -> LuaResult<u32> {
    let row = {
        let sim = borrow_state(state)?;
        selected_quest(&sim).and_then(|entry| sim.quest_log_entries.wrath_row_of(entry.quest_id))
    };
    push_number(state, row.unwrap_or(0) as f64)
}

pub(super) fn get_quest_log_index_by_id(state: &mut LuaState) -> LuaResult<u32> {
    let quest_id = i32::from_stack(state, 1)?;
    let row = borrow_state(state)?
        .quest_log_entries
        .wrath_row_of(quest_id);
    push_number(state, row.unwrap_or(0) as f64)
}

/// Header row of the zone that holds the given row.
pub(super) fn get_quest_sort_index(state: &mut LuaState) -> LuaResult<u32> {
    let row = row_argument(state, 1)?;
    let header = borrow_state(state)?
        .quest_log_entries
        .wrath_header_row_of(row);
    push_number(state, header.unwrap_or(0) as f64)
}

fn set_collapsed(state: &mut LuaState, collapsed: bool) -> LuaResult<u32> {
    let row = row_argument(state, 1)?;
    borrow_state_mut(state)?
        .quest_log_entries
        .set_wrath_collapsed(row, collapsed);
    dispatch_event_now(state, "QUEST_LOG_UPDATE", &[])?;
    Ok(0)
}

pub(super) fn collapse_quest_header(state: &mut LuaState) -> LuaResult<u32> {
    set_collapsed(state, true)
}

pub(super) fn expand_quest_header(state: &mut LuaState) -> LuaResult<u32> {
    set_collapsed(state, false)
}

/// Wrath passes a quest-log row, not a quest ID.
pub(super) fn get_quest_link(state: &mut LuaState) -> LuaResult<u32> {
    let row = row_argument(state, 1)?;
    let link = borrow_state(state)?
        .quest_log_entries
        .wrath_quest_at(row)
        .map(|entry| {
            format!(
                "|cffffff00|Hquest:{}:{}|h[{}]|h|r",
                entry.quest_id, entry.level, entry.title
            )
        });
    let Some(link) = link else { return Ok(0) };
    push_text(state, &link);
    Ok(1)
}

pub(super) fn is_unit_on_quest(state: &mut LuaState) -> LuaResult<u32> {
    let row = row_argument(state, 1)?;
    let unit = val_to_string(state, stack_val(state, 2)).unwrap_or_default();
    let on_quest = {
        let sim = borrow_state(state)?;
        let quest = sim.quest_log_entries.wrath_quest_at(row);
        quest.is_some_and(|entry| unit_is_on_quest(&sim, &unit, entry.quest_id))
    };
    state.push(flag(on_quest));
    Ok(1)
}
