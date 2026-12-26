//! Supplied character-select group metadata (Mainline list consumer).

use super::CharacterGroupInput;
use crate::lua_api::globals::real::stdlib_arguments::{optional_int32, usage_error};
use crate::lua_api::methods::{
    borrow_state, borrow_state_mut, create_string, create_table, table_set_num, table_set_static,
};
use crate::lua_bridge::{stack_val, table_set_rust_fn_static};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

pub(super) fn register(state: &mut LuaState) -> LuaResult<()> {
    table_set_rust_fn_static(state, state.global, "GetCharacterListGroupsInfo", groups)
}

/// `SetWarbandGroupCollapsedState(groupID, isCollapsed)` (VERIFIED, answer 285 part 2): the next
/// group list reports the state, an unknown group is ignored, and no event follows. The write
/// runs before the error for a missing `isCollapsed` (VERIFIED for Retail and Forever, UNKNOWN
/// for PTR), so the group expands.
pub(in crate::lua_api::globals::real) fn set_collapsed(state: &mut LuaState) -> LuaResult<u32> {
    const USAGE: &str = "Usage: SetWarbandGroupCollapsedState(groupID, isCollapsed)";
    if stack_val(state, 1).is_nil() {
        return Err(usage_error(state, 1, USAGE));
    }
    let group_id = optional_int32(state, 1, 0.0, USAGE)? as i32;
    let collapsed = stack_val(state, 2);
    store_collapsed(state, group_id, collapsed.is_truthy())?;
    if collapsed.is_nil() {
        return Err(usage_error(state, 2, USAGE));
    }
    Ok(0)
}

fn store_collapsed(state: &LuaState, group_id: i32, is_collapsed: bool) -> LuaResult<()> {
    let mut sim = borrow_state_mut(state)?;
    let mut groups = sim.glue_state.character_groups.iter_mut();
    if let Some(group) = groups.find(|group| i64::from(group.group_id) == i64::from(group_id)) {
        group.is_collapsed = is_collapsed;
    }
    Ok(())
}

fn groups(state: &mut LuaState) -> LuaResult<u32> {
    let groups = borrow_state(state)?.glue_state.character_groups.clone();
    let array = create_table(state);
    state.push(array);
    let Val::Table(array_ref) = array else {
        unreachable!()
    };
    for (index, group) in groups.iter().enumerate() {
        let row = group_row(state, group);
        table_set_num(state, array_ref, (index + 1) as f64, row);
    }
    Ok(1)
}

fn group_row(state: &mut LuaState, group: &CharacterGroupInput) -> Val {
    let row = create_table(state);
    let numbers = [
        ("groupID", group.group_id),
        ("warbandSceneID", group.warband_scene_id),
        ("randomWarbandSceneID", group.random_warband_scene_id),
        ("numCharSlots", group.num_char_slots),
        ("charStartIndex", group.char_start_index),
    ];
    for (key, value) in numbers {
        table_set_static(state, row, key, Val::Num(f64::from(value)));
    }
    let name = create_string(state, &group.name);
    table_set_static(state, row, "name", name);
    table_set_static(state, row, "isCollapsed", Val::Bool(group.is_collapsed));
    row
}
