//! Quest icons on the Wrath world map, from the simulator's quest area polygons.
//!
//! Consumer: `WorldMapFrame_DisplayQuestPOI` and `WorldMap_OpenToQuest`.

use super::{all_maps, push_numbers, selected_map, shown_map};
use crate::lua_bridge::FromStack;
use crate::quest_poi_blobs::{QuestPOIBlob, get_quest_blobs, get_quest_blobs_for_map};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

fn center(blob: &QuestPOIBlob) -> (f64, f64) {
    let sum = blob.vertices.iter().fold((0.0, 0.0), |(x, y), vertex| {
        (x + f64::from(vertex.0), y + f64::from(vertex.1))
    });
    let count = blob.vertices.len().max(1) as f64;
    (sum.0 / count, sum.1 / count)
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

/// `mapID, floor` for `SetMapByID`; map 0 when the quest has no area.
pub(crate) fn get_quest_world_map_area_id(state: &mut LuaState) -> LuaResult<u32> {
    let quest_id = u32::from_stack(state, 1)?;
    let area_id = get_quest_blobs(quest_id).iter().find_map(|blob| {
        let (_, map) = all_maps().find(|(_, map)| map.ui_map == blob.map_id)?;
        Some(map.area_id - 1)
    });
    Ok(push_numbers(state, &[f64::from(area_id.unwrap_or(0)), 0.0]))
}
