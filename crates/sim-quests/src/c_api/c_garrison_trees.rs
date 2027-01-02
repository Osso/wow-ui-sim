use crate::c_api::helpers::{ensure_namespace, set_table_array};
use crate::lua_api::methods::{borrow_state, create_table};
use crate::lua_bridge::{FromStack, table_set_rust_fn_static};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

pub fn register(state: &mut LuaState) -> LuaResult<()> {
    let namespace = ensure_namespace(state, "C_Garrison")?;
    table_set_rust_fn_static(
        state,
        namespace,
        "GetCurrentGarrTalentTreeID",
        current_tree_id,
    )?;
    table_set_rust_fn_static(
        state,
        namespace,
        "GetCurrentGarrTalentTreeFriendshipFactionID",
        current_friendship_faction_id,
    )?;
    table_set_rust_fn_static(
        state,
        namespace,
        "GetTalentTreeIDsByClassID",
        tree_ids_by_class,
    )?;
    Ok(())
}

fn current_tree_id(state: &mut LuaState) -> LuaResult<u32> {
    let id = borrow_state(state)?.garrison_trees.current_tree_id;
    state.push(id.map_or(Val::Nil, |id| Val::Num(id as f64)));
    Ok(1)
}

fn current_friendship_faction_id(state: &mut LuaState) -> LuaResult<u32> {
    let id = {
        let sim = borrow_state(state)?;
        let trees = &sim.garrison_trees;
        trees
            .current_tree_id
            .and_then(|id| trees.friendship_factions.get(&id).copied())
    };
    state.push(id.map_or(Val::Nil, |id| Val::Num(id as f64)));
    Ok(1)
}

fn tree_ids_by_class(state: &mut LuaState) -> LuaResult<u32> {
    let garrison_type = i64::from_stack(state, 1)?;
    let class_id = i64::from_stack(state, 2)?;
    let ids = {
        let sim = borrow_state(state)?;
        super::c_garrison_talents::catalog(&sim).tree_ids_by_class(garrison_type, class_id)
    };
    if ids.is_empty() {
        return Ok(0);
    }
    let array = create_table(state);
    for (index, id) in ids.iter().enumerate() {
        set_table_array(state, array, index as i64 + 1, Val::Num(*id as f64));
    }
    state.push(array);
    Ok(1)
}
