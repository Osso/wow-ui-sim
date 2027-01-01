//! Floors of the shown Wrath map. Of the zone maps only Dalaran has floors; maps of instances are not modeled.

use super::{push_numbers, redraw, selected_map, shown_map};
use crate::lua_api::methods::{borrow_state, borrow_state_mut};
use crate::lua_bridge::FromStack;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

/// VERIFIED count: `DUNGEON_FLOOR_DALARAN1` and `DUNGEON_FLOOR_DALARAN2` in `GlobalStrings.lua`.
fn floor_count(selected: (i32, i32)) -> i32 {
    match shown_map(selected) {
        Some(map) if map.file == "Dalaran" => 2,
        _ => 0,
    }
}

pub(in super::super) fn get_num_dungeon_map_levels(state: &mut LuaState) -> LuaResult<u32> {
    let count = floor_count(selected_map(state)?);
    Ok(push_numbers(state, &[count.into()]))
}

/// The floor from 1, or 0 on a map without floors.
pub(in super::super) fn get_current_map_dungeon_level(state: &mut LuaState) -> LuaResult<u32> {
    let level = {
        let legacy = &borrow_state(state)?.wrath_legacy;
        let count = floor_count(legacy.selected_map);
        (legacy.selected_floor + 1).min(count)
    };
    Ok(push_numbers(state, &[level.into()]))
}

/// INFERRED: a floor that the map does not have keeps the shown one.
pub(in super::super) fn set_dungeon_map_level(state: &mut LuaState) -> LuaResult<u32> {
    let level = i32::from_stack(state, 1)?;
    if (1..=floor_count(selected_map(state)?)).contains(&level) {
        borrow_state_mut(state)?.wrath_legacy.selected_floor = level - 1;
        redraw(state)?;
    }
    Ok(0)
}

/// A terrain map is the first level of some instance maps; Dalaran has none.
pub(in super::super) fn dungeon_uses_terrain_map(state: &mut LuaState) -> LuaResult<u32> {
    state.push(Val::Bool(false));
    Ok(1)
}
