//! Supplied console collection metadata. This catalog does not execute scripts.
use super::{
    borrow_state, borrow_state_mut, create_string, create_table, read_input, register_methods,
    set_table_array,
};
use crate::lua_api::methods::create_table_with_fields;
use crate::lua_bridge::FromStack;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val, runtime_error};
pub(super) use sim_base::c_api::scenario_observations::console_catalog::ConsoleCatalog;
use std::collections::BTreeSet;

pub fn supply(state: &mut LuaState) -> LuaResult<u32> {
    let catalog: ConsoleCatalog = read_input(state)?;
    let mut tags = BTreeSet::new();
    for row in catalog.collections.values() {
        if let Some(tag) = &row.tag {
            if !tags.insert(tag) {
                return Err(runtime_error("duplicate console collection tag"));
            }
        }
    }
    borrow_state_mut(state)?
        .scenario_observations
        .console_catalog = catalog;
    Ok(0)
}

pub fn register(state: &mut LuaState) -> LuaResult<()> {
    // Retail and Forever ConsoleScriptCollectionDocumentation.lua:11,26,41.
    register_methods(
        state,
        "C_ConsoleScriptCollection",
        &[
            ("GetCollectionDataByID", collection_by_id),
            ("GetCollectionDataByTag", collection_by_tag),
            ("GetElements", collection_elements),
            ("GetScriptData", script_data),
        ],
    )
}

fn collection_by_id(state: &mut LuaState) -> LuaResult<u32> {
    let id = u32::from_stack(state, 1)?;
    let name = borrow_state(state)?
        .scenario_observations
        .console_catalog
        .collections
        .get(&id)
        .map(|row| row.name.clone());
    push_collection(state, name.map(|name| (id, name)))
}

/// INFERRED: nil for an unknown script, as for an unknown collection.
fn script_data(state: &mut LuaState) -> LuaResult<u32> {
    let id = u32::from_stack(state, 1)?;
    let script = borrow_state(state)?
        .scenario_observations
        .console_catalog
        .scripts
        .get(&id)
        .cloned();
    let value = match script {
        Some(script) => {
            let fields = [
                ("ID", Val::Num(f64::from(id))),
                ("name", create_string(state, &script.name)),
                ("help", create_string(state, &script.help)),
                ("script", create_string(state, &script.script)),
                ("params", create_string(state, &script.params)),
                ("isLuaScript", Val::Bool(script.is_lua_script)),
            ];
            create_table_with_fields(state, &fields)
        }
        None => Val::Nil,
    };
    state.push(value);
    Ok(1)
}

fn collection_by_tag(state: &mut LuaState) -> LuaResult<u32> {
    let tag = String::from_stack(state, 1)?;
    let row = borrow_state(state)?
        .scenario_observations
        .console_catalog
        .collections
        .iter()
        .find(|(_, row)| row.tag.as_deref() == Some(tag.as_str()))
        .map(|(&id, row)| (id, row.name.clone()));
    push_collection(state, row)
}

fn push_collection(state: &mut LuaState, row: Option<(u32, String)>) -> LuaResult<u32> {
    let value = match row {
        Some((id, name)) => {
            let name = create_string(state, &name);
            create_table_with_fields(state, &[("ID", Val::Num(f64::from(id))), ("name", name)])
        }
        None => Val::Nil,
    };
    state.push(value);
    Ok(1)
}

fn collection_elements(state: &mut LuaState) -> LuaResult<u32> {
    let id = u32::from_stack(state, 1)?;
    let rows = borrow_state(state)?
        .scenario_observations
        .console_catalog
        .collections
        .get(&id)
        .map(|row| row.elements.clone())
        .unwrap_or_default();
    let result = create_table(state);
    for (index, row) in rows.into_iter().enumerate() {
        let value = create_table_with_fields(
            state,
            &[
                ("collectionID", optional_id(row.collection_id)),
                ("consoleScriptID", optional_id(row.console_script_id)),
            ],
        );
        set_table_array(state, result, index as i64 + 1, value);
    }
    state.push(result);
    Ok(1)
}

fn optional_id(id: Option<u32>) -> Val {
    id.map_or(Val::Nil, |id| Val::Num(f64::from(id)))
}
