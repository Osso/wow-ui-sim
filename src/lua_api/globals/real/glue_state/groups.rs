//! Supplied character-select group metadata (Mainline list consumer).

use super::CharacterGroupInput;
use crate::lua_api::methods::{
    borrow_state, borrow_state_mut, create_string, create_table, table_set_num, table_set_static,
};
use crate::lua_bridge::{FromStack, stack_val, table_set_rust_fn_static};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

pub(super) fn register(state: &mut LuaState) -> LuaResult<()> {
    let functions: [(&'static str, rilua::RustFn); 2] = [
        ("GetCharacterListGroupsInfo", groups),
        ("SetWarbandGroupCollapsedState", set_collapsed),
    ];
    for (name, function) in functions {
        table_set_rust_fn_static(state, state.global, name, function)?;
    }
    Ok(())
}

/// `SetWarbandGroupCollapsedState(groupID, collapsed)`: the next group list reports the
/// state. INFERRED from the list consumer: no return value, and an unknown group is ignored.
fn set_collapsed(state: &mut LuaState) -> LuaResult<u32> {
    let group_id = u32::from_stack(state, 1)?;
    let collapsed = !matches!(stack_val(state, 2), Val::Nil | Val::Bool(false));
    let mut sim = borrow_state_mut(state)?;
    let groups = &mut sim.glue_state.character_groups;
    if let Some(group) = groups.iter_mut().find(|group| group.group_id == group_id) {
        group.is_collapsed = collapsed;
    }
    Ok(0)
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
