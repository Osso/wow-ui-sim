//! Supplied BountyInfo snapshots for Retail's selected CovenantCalling consumer.
use crate::c_api::helpers::set_table_array;
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::{borrow_state, borrow_state_mut, create_string, create_table};
use crate::lua_bridge::{FromStack, TableBuilder, table_set_rust_fn_static};
use rilua::vm::{gc::arena::GcRef, state::LuaState, table::Table};
use rilua::{LuaResult, Val, runtime_error};

#[derive(Debug, Clone, serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct Calling {
    #[serde(rename = "questID")]
    quest_id: u32,
    #[serde(rename = "factionID")]
    faction_id: u32,
    icon: u32,
    num_objectives: u32,
    turnin_requirement_text: Option<String>,
}

pub(super) fn register(state: &mut LuaState, namespace: GcRef<Table>) -> LuaResult<()> {
    table_set_rust_fn_static(state, namespace, "RequestCallings", request_callings)
}

pub(super) fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    builder.set_function("SetCovenantCallings", set_callings)
}

fn set_callings(state: &mut LuaState) -> LuaResult<u32> {
    let json = String::from_stack(state, 1)?;
    let rows: Vec<Calling> = serde_json::from_str(&json)
        .map_err(|error| runtime_error(format!("SetCovenantCallings: {error}")))?;
    if rows.iter().any(|row| row.quest_id == 0) {
        return Err(runtime_error(
            "SetCovenantCallings: expected positive quest IDs",
        ));
    }
    borrow_state_mut(state)?.quest_log_entries.calling_rows = rows;
    Ok(0)
}

fn request_callings(state: &mut LuaState) -> LuaResult<u32> {
    let rows = borrow_state(state)?.quest_log_entries.calling_rows.clone();
    let result = create_table(state);
    for (index, row) in rows.iter().enumerate() {
        let row = calling_table(state, row);
        set_table_array(state, result, index as i64 + 1, row);
    }
    dispatch_event_now(state, "COVENANT_CALLINGS_UPDATED", &[result])?;
    Ok(0)
}

fn calling_table(state: &mut LuaState, row: &Calling) -> Val {
    use crate::lua_api::methods::table_set_static;
    let table = create_table(state);
    for (name, value) in [
        ("questID", row.quest_id),
        ("factionID", row.faction_id),
        ("icon", row.icon),
        ("numObjectives", row.num_objectives),
    ] {
        table_set_static(state, table, name, Val::Num(f64::from(value)));
    }
    if let Some(text) = &row.turnin_requirement_text {
        let text = create_string(state, text);
        table_set_static(state, table, "turninRequirementText", text);
    }
    table
}
