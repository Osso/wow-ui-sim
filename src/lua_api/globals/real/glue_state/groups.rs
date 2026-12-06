//! Supplied character-select group metadata (Retail list consumer).

use super::CharacterGroupInput;
use crate::lua_api::methods::{
    borrow_state, create_string, create_table, table_set_num, table_set_static,
};
use crate::lua_bridge::table_set_rust_fn_static;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

pub(super) fn register(state: &mut LuaState) -> LuaResult<()> {
    table_set_rust_fn_static(state, state.global, "GetCharacterListGroupsInfo", groups)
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
