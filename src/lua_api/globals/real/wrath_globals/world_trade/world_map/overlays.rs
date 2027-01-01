//! Explored areas of the shown Wrath map: `WorldMapFrame.lua:304` draws each over the base map.
//!
//! Every area is explored, as in [`crate::map_exploration`] of the later clients.

use super::{push_numbers, selected_map, shown_map};
use crate::lua_api::methods::create_string;
use crate::lua_bridge::FromStack;
use rilua::LuaResult;
use rilua::vm::state::LuaState;

/// `tools/gen_wrath_map_overlays.py`: folder, texture, width, height, left and top.
const AREAS: &str = include_str!("../../../../../../../data/wrath_map_overlays.tsv");

/// The rows of a map folder without the folder.
fn areas(folder: &str) -> impl Iterator<Item = &'static str> {
    AREAS.lines().filter_map(move |line| {
        let (name, area) = line.split_once('\t')?;
        name.eq_ignore_ascii_case(folder).then_some(area)
    })
}

pub(in super::super) fn get_num_map_overlays(state: &mut LuaState) -> LuaResult<u32> {
    let count = shown_map(selected_map(state)?).map_or(0, |map| areas(map.file).count());
    Ok(push_numbers(state, &[count as f64]))
}

/// `GetMapOverlayInfo(index)`: texture, width, height, left, top, and a map point that is 0, 0
/// (INFERRED: the stock map reads it and does not use it).
pub(in super::super) fn get_map_overlay_info(state: &mut LuaState) -> LuaResult<u32> {
    let index = i32::from_stack(state, 1)?;
    let row = usize::try_from(index).ok().and_then(|i| i.checked_sub(1));
    let (Some(row), Some(map)) = (row, shown_map(selected_map(state)?)) else {
        return Ok(0);
    };
    let Some(mut fields) = areas(map.file).nth(row).map(|area| area.split('\t')) else {
        return Ok(0);
    };
    let name = fields.next().unwrap_or_default();
    let texture = create_string(state, &format!("Interface\\WorldMap\\{}\\{name}", map.file));
    state.push(texture);
    let place: Vec<f64> = fields.filter_map(|field| field.parse().ok()).collect();
    Ok(1 + push_numbers(state, &place) + push_numbers(state, &[0.0, 0.0]))
}
