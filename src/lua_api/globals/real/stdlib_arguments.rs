//! Argument conversions for the client extensions to the Lua standard libraries.

use crate::c_api::number_argument::{NumberKind, checked_number};
use crate::lua_bridge::stack_val;
use rilua::vm::gc::arena::GcRef;
use rilua::vm::state::LuaState;
use rilua::vm::table::Table;
use rilua::{LuaError, LuaResult, Val};

pub(crate) fn table_argument(state: &LuaState, usage: &str) -> LuaResult<GcRef<Table>> {
    match stack_val(state, 1) {
        Val::Table(table) => Ok(table),
        _ => Err(usage_error(state, 1, usage)),
    }
}

pub(crate) fn usage_error(state: &LuaState, index: i32, usage: &str) -> LuaError {
    rilua::stdlib::arg_error(state, index as usize, usage)
}

pub(super) fn detailed_usage_error(
    state: &LuaState,
    index: i32,
    detail: &str,
    usage: &str,
) -> LuaError {
    if stack_val(state, index).is_nil() {
        return usage_error(state, index, usage);
    }
    usage_error(state, index, &format!("{detail} - {usage}"))
}

/// The first argument as a truncated number. The error of another type is `usage` alone.
pub(crate) fn usage_integer(state: &LuaState, usage: &str) -> LuaResult<i32> {
    let number =
        coerce_number(state, stack_val(state, 1)).ok_or_else(|| rilua::runtime_error(usage))?;
    crate::c_api::number_argument::truncated_integer(number)
}

pub(crate) fn coerce_number(state: &LuaState, value: Val) -> Option<f64> {
    match value {
        Val::Num(number) => Some(number),
        Val::Str(reference) => state
            .gc
            .string_arena
            .get(reference)
            .and_then(|string| crate::c_api::parse_numeric_string(string.data())),
        _ => None,
    }
}

pub(super) fn optional_int32(
    state: &LuaState,
    index: i32,
    default: f64,
    usage: &str,
) -> LuaResult<f64> {
    let value = stack_val(state, index);
    if value.is_nil() {
        return Ok(default);
    }
    checked_number(state, value, NumberKind::Int32, usage)
        .map_err(|reason| usage_error(state, index, &reason))
}
