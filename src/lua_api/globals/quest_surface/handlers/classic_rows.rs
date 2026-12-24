//! Classic quest log rows: the catalogue rows of the quests that the model holds.
//! The shared handlers number the whole catalogue; the readers here translate the row.
//! An accepted quest that is not in the catalogue has no row.

use super::super::{SurfaceFn, legacy_globals};
use super::*;

pub(in super::super) const LEGACY_READS: &[(&str, SurfaceFn)] = &[
    ("GetNumQuestLogEntries", num_entries),
    ("GetNumQuestWatches", num_watches),
    ("GetQuestLogTitle", |state| {
        at_log_row(state, 1, get_quest_log_title)
    }),
    ("SelectQuestLogEntry", |state| {
        at_log_row(state, 1, select_quest_log_entry)
    }),
    ("GetQuestLogIsAutoComplete", |state| {
        at_log_row(state, 1, get_quest_log_is_auto_complete)
    }),
    ("GetNumQuestLeaderBoards", |state| {
        at_log_row(state, 1, legacy_globals::get_num_quest_leaderboards)
    }),
    ("GetQuestLogLeaderBoard", |state| {
        at_log_row(state, 2, legacy_globals::get_quest_log_leaderboard)
    }),
    ("GetQuestLogIndexByID", |state| {
        let quest_id = Option::<i32>::from_stack(state, 1)?.unwrap_or(0);
        push_log_row(state, quest_id)
    }),
    ("GetQuestLogSelection", |state| {
        let quest_id = selected_quest_id(state)?;
        push_log_row(state, quest_id)
    }),
];

/// Catalogue rows in the log: the header while a quest follows it, then the active quests.
fn catalogue_rows(state: &LuaState) -> LuaResult<Vec<i32>> {
    let sim = borrow_state(state)?;
    let rows: Vec<i32> = (1..)
        .zip(QUEST_LOG)
        .filter_map(|(row, entry)| match entry {
            QuestLogEntry::Header { .. } => Some(row),
            QuestLogEntry::Quest { quest_id, .. } => {
                let mut quests = sim.quest_log_entries.entries.iter();
                quests
                    .any(|quest| quest.quest_id == *quest_id)
                    .then_some(row)
            }
        })
        .collect();
    Ok(if rows.len() > 1 { rows } else { Vec::new() })
}

fn num_entries(state: &mut LuaState) -> LuaResult<u32> {
    let rows = catalogue_rows(state)?.len();
    let quests = borrow_state(state)?.quest_log_entries.entries.len();
    state.push(Val::Num(rows as f64));
    state.push(Val::Num(quests as f64));
    Ok(2)
}

/// Every quest row is watched, in log order.
fn num_watches(state: &mut LuaState) -> LuaResult<u32> {
    let quests = catalogue_rows(state)?.len().saturating_sub(1);
    state.push(Val::Num(quests as f64));
    Ok(1)
}

fn push_log_row(state: &mut LuaState, quest_id: i32) -> LuaResult<u32> {
    let rows = catalogue_rows(state)?;
    let row = find_quest_by_id(quest_id).and_then(|(row, _)| rows.iter().position(|r| *r == row));
    state.push(Val::Num(row.map_or(0, |index| index + 1) as f64));
    Ok(1)
}

/// Runs a catalogue reader for the log row in argument `arg`; row 0 means no row.
fn at_log_row(state: &mut LuaState, arg: usize, read: SurfaceFn) -> LuaResult<u32> {
    if let Some(row) = Option::<f64>::from_stack(state, arg as i32)? {
        let rows = catalogue_rows(state)?;
        let row = rows.get((row as usize).wrapping_sub(1)).copied();
        state.stack_set(state.base + arg - 1, Val::Num(f64::from(row.unwrap_or(0))));
    }
    read(state)
}
