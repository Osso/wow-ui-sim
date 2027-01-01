//! INFERRED keyed identity and display strings for supplied illusion rows.
use crate::c_api::c_transmog_collection::write_illusion_fields;
use crate::lua_api::methods::{borrow_state, create_string, create_table};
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
    let supplied = sim.collection_observation.illusion_strings.get(&id);
    Ok(supplied.cloned().or_else(|| client_strings(id)))
}

#[cfg(feature = "retail-12-0-5")]
fn client_strings(id: i64) -> Option<IllusionStrings> {
    let texts = crate::c_api::c_transmog_collection::illusion_catalog::texts(id.try_into().ok()?)?;
    Some(IllusionStrings {
        name: texts.name,
        hyperlink: texts.hyperlink,
        source_text: texts.source_text,
    })
}

/// The tables of the other clients have no illusions.
#[cfg(not(feature = "retail-12-0-5"))]
fn client_strings(_id: i64) -> Option<IllusionStrings> {
    None
}
