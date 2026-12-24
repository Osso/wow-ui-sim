//! Quests of the shown Wrath map, and their icons from the simulator's quest area polygons.
//!
//! Consumers: `WorldMapFrame_UpdateQuests`, `WorldMapFrame_DisplayQuestPOI` and
//! `WatchFrame_GetCurrentMapQuests`.

use super::{push_numbers, selected_map, shown_map};
use crate::c_api::quest_objectives::objectives_for_quest;
use crate::lua_api::methods::borrow_state;
use crate::lua_api::sim_substates::WrathRow;
use crate::lua_api::state::{QuestLogEntry, SimState};
use crate::lua_bridge::FromStack;
use crate::quest_poi_blobs::{QuestPOIBlob, get_quest_blobs_for_map};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

fn center(blob: &QuestPOIBlob) -> (f64, f64) {
    let sum = blob.vertices.iter().fold((0.0, 0.0), |(x, y), vertex| {
        (x + f64::from(vertex.0), y + f64::from(vertex.1))
    });
    let count = blob.vertices.len().max(1) as f64;
    (sum.0 / count, sum.1 / count)
}

/// The rule of `WorldMapFrame_UpdateQuests`: a failed quest is open, and a quest without
/// objectives is complete. The simulator asks no money for a quest.
fn is_listed_complete(sim: &SimState, quest: &QuestLogEntry) -> bool {
    !quest.is_failed
        && (quest.is_complete
            || objectives_for_quest(&sim.quest_log_entries, quest.quest_id).is_empty())
}

/// `(quest ID, log row)` of the quests with objectives on the shown map: complete quests
/// first, each group in log-row order (INFERRED from the consumers).
fn shown_quests(sim: &SimState) -> Vec<(i32, usize)> {
    let Some(map) = shown_map(sim.wrath_legacy.selected_map) else {
        return Vec::new();
    };
    let area = map.area_id - 1;
    let rows = sim.quest_log_entries.wrath_rows().rows;
    let numbered = rows.iter().zip(1..).filter_map(|(row, number)| match row {
        WrathRow::Quest(quest) => Some((*quest, number)),
        WrathRow::Header { .. } => None,
    });
    let mut quests: Vec<_> = numbered
        .filter(|(quest, _)| quest.wrath.map_area.is_some_and(|(id, _)| id == area))
        .collect();
    quests.sort_by_key(|&(quest, _)| !is_listed_complete(sim, quest));
    let ids = quests.into_iter().map(|(quest, row)| (quest.quest_id, row));
    ids.collect()
}

/// `QuestMapUpdateAllQuests()`: the number of quests of the shown map.
pub(crate) fn quest_map_update_all_quests(state: &mut LuaState) -> LuaResult<u32> {
    let count = shown_quests(&borrow_state(state)?).len();
    Ok(push_numbers(state, &[count as f64]))
}

/// `questID, questLogIndex` of one quest of the shown map; nothing outside the list.
pub(crate) fn quest_poi_get_quest_id_by_visible_index(state: &mut LuaState) -> LuaResult<u32> {
    let index = usize::try_from(i32::from_stack(state, 1)?).unwrap_or(0);
    let quests = shown_quests(&borrow_state(state)?);
    let Some(&(quest_id, row)) = index.checked_sub(1).and_then(|index| quests.get(index)) else {
        return Ok(0);
    };
    Ok(push_numbers(state, &[f64::from(quest_id), row as f64]))
}

/// `completed, x, y, objective`; nothing when the shown map has no area of the quest.
pub(crate) fn quest_poi_get_icon_info(state: &mut LuaState) -> LuaResult<u32> {
    let quest_id = u32::from_stack(state, 1)?;
    let Some(map) = shown_map(selected_map(state)?) else {
        return Ok(0);
    };
    let Some(blob) = get_quest_blobs_for_map(quest_id, map.ui_map)
        .into_iter()
        .next()
    else {
        return Ok(0);
    };
    let (x, y) = center(blob);
    state.push(Val::Nil);
    push_numbers(state, &[x, y]);
    state.push(Val::Nil);
    Ok(4)
}
