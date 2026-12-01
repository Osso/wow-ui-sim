//! Supplied records for the original event toast manager and its level-up links.

use std::collections::{HashMap, VecDeque};

use rilua::{LuaResult, Val, runtime_error, vm::state::LuaState};
use serde::Deserialize;
use serde_json::Value;

use crate::c_api::helpers::{allocate_lua_value_from_json, ensure_namespace, global_val};
use crate::lua_api::methods::{borrow_state, borrow_state_mut, call_function_state, table_set};
use crate::lua_bridge::{FromStack, TableBuilder, table_set_rust_fn_static};

#[derive(Debug, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub(super) struct ToastSnapshot {
    queue: VecDeque<Value>,
    levels: HashMap<i32, Vec<Value>>,
}

pub(crate) fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    builder.set_function("SetEventToastSnapshot", set_snapshot)
}

fn set_snapshot(state: &mut LuaState) -> LuaResult<u32> {
    let json = String::from_stack(state, 1)?;
    let snapshot: ToastSnapshot = serde_json::from_str(&json)
        .map_err(|error| runtime_error(format!("SetEventToastSnapshot: {error}")))?;
    if !snapshot
        .queue
        .iter()
        .chain(snapshot.levels.values().flatten())
        .all(valid_toast)
    {
        return Err(runtime_error(
            "SetEventToastSnapshot: invalid EventToastInfo record",
        ));
    }
    borrow_state_mut(state)?.scenario_observations.event_toasts = snapshot;
    Ok(0)
}

pub(crate) fn register(state: &mut LuaState) -> LuaResult<()> {
    let namespace = ensure_namespace(state, "C_EventToastManager")?;
    table_set_rust_fn_static(state, namespace, "GetNextToastToDisplay", next_toast)?;
    table_set_rust_fn_static(state, namespace, "RemoveCurrentToast", remove_toast)?;
    table_set_rust_fn_static(
        state,
        namespace,
        "GetLevelUpDisplayToastsFromLevel",
        level_toasts,
    )
}

fn valid_toast(value: &Value) -> bool {
    const TEXT_FIELDS: &[&str] = &[
        "title",
        "subtitle",
        "instructionText",
        "link",
        "uiTextureKit",
    ];
    const INTEGER_FIELDS: &[&str] = &[
        "eventToastID",
        "iconFileID",
        "eventType",
        "displayType",
        "sortOrder",
        "flags",
    ];
    TEXT_FIELDS.iter().all(|key| value[*key].is_string())
        && INTEGER_FIELDS
            .iter()
            .all(|key| value[*key].as_i64().is_some())
        && value.get("colorTint").is_none_or(valid_tint)
}

fn valid_tint(tint: &Value) -> bool {
    tint.is_null() || ["r", "g", "b"].iter().all(|key| tint[*key].is_number())
}

fn next_toast(state: &mut LuaState) -> LuaResult<u32> {
    let next = borrow_state(state)?
        .scenario_observations
        .event_toasts
        .queue
        .front()
        .cloned();
    let Some(next) = next else { return Ok(0) };
    let value = toast_table(state, &next)?;
    state.push(value);
    Ok(1)
}

fn remove_toast(state: &mut LuaState) -> LuaResult<u32> {
    borrow_state_mut(state)?
        .scenario_observations
        .event_toasts
        .queue
        .pop_front();
    Ok(0)
}

fn level_toasts(state: &mut LuaState) -> LuaResult<u32> {
    let level = i32::from_stack(state, 1)?;
    let records = borrow_state(state)?
        .scenario_observations
        .event_toasts
        .levels
        .get(&level)
        .cloned();
    let table = crate::lua_api::methods::create_table(state);
    state.push(table);
    for (index, record) in (1..).zip(records.into_iter().flatten()) {
        let toast = toast_table(state, &record)?;
        super::helpers::set_table_array(state, table, index, toast);
    }
    Ok(1)
}

fn toast_table(state: &mut LuaState, record: &Value) -> LuaResult<Val> {
    let mixin = match record.get("colorTint").filter(|tint| !tint.is_null()) {
        Some(tint) => Some(create_tint(state, tint)?),
        None => None,
    };
    let row = allocate_lua_value_from_json(state, record);
    if let Some(mixin) = mixin {
        table_set(state, row, "colorTint", mixin);
    }
    Ok(row)
}

fn create_tint(state: &mut LuaState, tint: &Value) -> LuaResult<Val> {
    let factory = global_val(state, "CreateColor");
    let color = ["r", "g", "b"].map(|key| Val::Num(tint[key].as_f64().expect("validated color")));
    call_function_state(state, factory, &color)
}
