//! Quests of the shown Wrath map, and their icons and areas from the simulator's quest area
//! polygons.
//!
//! Consumers: `WorldMapFrame_UpdateQuests`, `WorldMapFrame_DisplayQuestPOI`,
//! `WatchFrame_GetCurrentMapQuests` and `WorldMapBlobFrame` (a `QuestPOIFrame`).

use super::{push_numbers, selected_map, shown_map};
use crate::c_api::quest_objectives::objectives_for_quest;
use crate::lua_api::methods::{borrow_state, borrow_state_mut, frame_id_from_stack};
use crate::lua_api::sim_substates::WrathRow;
use crate::lua_api::state::{QuestLogEntry, SimState};
use crate::lua_bridge::{FromStack, stack_val, table_set_rust_fn_static};
use crate::quest_poi_blobs::{QuestPOIBlob, get_quest_blobs_for_map, hit_test_blobs};
use rilua::vm::gc::arena::GcRef;
use rilua::vm::state::LuaState;
use rilua::vm::table::Table;
use rilua::{LuaResult, Val};

/// The Wrath forms of the `QuestPOIFrame` methods.
pub(crate) fn register_blob_methods(state: &mut LuaState, mt: GcRef<Table>) -> LuaResult<()> {
    table_set_rust_fn_static(state, mt, "DrawQuestBlob", draw_quest_blob)?;
    table_set_rust_fn_static(state, mt, "UpdateMouseOverTooltip", hovered_quest)?;
    table_set_rust_fn_static(state, mt, "GetNumTooltips", num_tooltips)
}

/// `DrawQuestBlob(questID, shown)` draws the quest's areas on the shown map or removes them.
fn draw_quest_blob(state: &mut LuaState) -> LuaResult<u32> {
    let frame = frame_id_from_stack(state, 1)?;
    let quest_id = u32::from_stack(state, 2)?;
    let shown = !matches!(stack_val(state, 3), Val::Nil | Val::Bool(false));
    let map = shown_map(selected_map(state)?).map_or(0, |map| map.ui_map);
    let mut sim = borrow_state_mut(state)?;
    let blob = sim.quest_blobs.entry(frame).or_default();
    blob.map_id = map;
    if shown {
        blob.insert_active_quest(quest_id);
    } else {
        blob.remove_active_quest(quest_id);
    }
    sim.widgets.mark_visual_dirty(frame);
    Ok(0)
}

/// `UpdateMouseOverTooltip(x, y)`: quest log row and objective count of the drawn quest
/// under the cursor. `WorldMapQuestPOI_SetTooltip` passes the row to `GetQuestLogTitle`.
fn hovered_quest(state: &mut LuaState) -> LuaResult<u32> {
    let frame = frame_id_from_stack(state, 1)?;
    let (x, y) = (f64::from_stack(state, 2)?, f64::from_stack(state, 3)?);
    let hovered = {
        let sim = borrow_state(state)?;
        sim.quest_blobs
            .get(&frame)
            .and_then(|blob| hit_test_blobs(&blob.active_quests, blob.map_id, x as f32, y as f32))
            .and_then(|(quest, _)| {
                let log = &sim.quest_log_entries;
                let row = log.wrath_row_of(quest as i32)?;
                Some((row, objectives_for_quest(log, quest as i32).len()))
            })
    };
    let Some((row, objectives)) = hovered else {
        return Ok(0);
    };
    Ok(push_numbers(state, &[row as f64, objectives as f64]))
}

/// The simulator's areas name no objective, so the tooltip lists all of them.
fn num_tooltips(state: &mut LuaState) -> LuaResult<u32> {
    Ok(push_numbers(state, &[0.0]))
}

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
    let count = shown_quests(&*borrow_state(state)?).len();
    Ok(push_numbers(state, &[count as f64]))
}

/// `questID, questLogIndex` of one quest of the shown map; nothing outside the list.
pub(crate) fn quest_poi_get_quest_id_by_visible_index(state: &mut LuaState) -> LuaResult<u32> {
    let index = usize::try_from(i32::from_stack(state, 1)?).unwrap_or(0);
    let quests = shown_quests(&*borrow_state(state)?);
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
