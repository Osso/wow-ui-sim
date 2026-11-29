//! INFERRED keyed identity and display strings for supplied illusion rows.
use super::borrow_state;
use crate::c_api::c_transmog_collection::write_illusion_fields;
use crate::lua_api::methods::{create_string, create_table};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

#[derive(Debug, Clone, serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct IllusionStrings {
    name: String,
    hyperlink: String,
    source_text: Option<String>,
}

fn source_id(state: &LuaState) -> LuaResult<i64> {
    crate::c_api::c_transmog_collection::appearance_sources::read_source_id(state)
}

pub(super) fn info(state: &mut LuaState) -> LuaResult<u32> {
    let id = source_id(state)?;
    let row = borrow_state(state)?
        .transmog_illusions
        .iter()
        .find(|row| i64::from(row.source_id) == id)
        .cloned();
    let Some(row) = row else {
        return Ok(0);
    };
    let table = create_table(state);
    state.push(table);
    write_illusion_fields(state, table, &row);
    Ok(1)
}

pub(super) fn strings(state: &mut LuaState) -> LuaResult<u32> {
    let id = source_id(state)?;
    let data = read_strings(state, id)?;
    let Some(data) = data else {
        return Ok(0);
    };
    let value = create_string(state, &data.name);
    state.push(value);
    let value = create_string(state, &data.hyperlink);
    state.push(value);
    let value = data
        .source_text
        .as_deref()
        .map_or(Val::Nil, |text| create_string(state, text));
    state.push(value);
    Ok(3)
}

fn read_strings(state: &LuaState, id: i64) -> LuaResult<Option<IllusionStrings>> {
    let sim = borrow_state(state)?;
    let exists = sim
        .transmog_illusions
        .iter()
        .any(|row| i64::from(row.source_id) == id);
    if !exists {
        return Ok(None);
    }
    Ok(sim
        .scenario_observations
        .collection_observation
        .illusion_strings
        .get(&id)
        .cloned())
}
