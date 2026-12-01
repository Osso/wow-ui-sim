//! INFERRED Retail service display rows from GlueXML/Mainline/CharacterSelect.lua.
use super::{
    TableBuilder, borrow_state, borrow_state_mut, create_table, read_input, register_methods,
    set_table_array,
};
use crate::lua_api::globals::real::protected_globals::protected_call_refused;
use crate::lua_api::methods::create_table_with_fields;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val, runtime_error};
use std::collections::BTreeSet;

#[derive(Clone, Debug, serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct ServiceDisplayRow {
    #[serde(rename = "serviceID")]
    service_id: u32,
    #[serde(rename = "isVAS")]
    is_vas: bool,
    priority: i32,
}

pub(super) fn register(state: &mut LuaState) -> LuaResult<()> {
    register_methods(
        state,
        "C_CharacterServices",
        &[("GetCharacterServiceDisplayInfo", query)],
    )
}

pub(super) fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    builder.set_function("SetCharacterServiceDisplayCatalog", supply)
}

fn query(state: &mut LuaState) -> LuaResult<u32> {
    if protected_call_refused(
        state,
        "C_CharacterServices.GetCharacterServiceDisplayInfo",
        false,
    )? {
        return Ok(0);
    }
    let rows = borrow_state(state)?
        .scenario_observations
        .character_service_display
        .clone();
    let result = create_table(state);
    for (index, row) in rows.into_iter().enumerate() {
        let row = create_table_with_fields(
            state,
            &[
                ("serviceID", Val::Num(row.service_id.into())),
                ("isVAS", Val::Bool(row.is_vas)),
                ("priority", Val::Num(row.priority.into())),
            ],
        );
        set_table_array(state, result, index as i64 + 1, row);
    }
    state.push(result);
    Ok(1)
}

fn supply(state: &mut LuaState) -> LuaResult<u32> {
    let rows: Vec<ServiceDisplayRow> = read_input(state)?;
    let mut seen = BTreeSet::new();
    if rows
        .iter()
        .any(|row| !seen.insert((row.is_vas, row.service_id)))
    {
        return Err(runtime_error(
            "duplicate character service display selector",
        ));
    }
    borrow_state_mut(state)?
        .scenario_observations
        .character_service_display = rows;
    Ok(0)
}
