#[cfg(feature = "native-duration-formatting")]
pub mod units;

use crate::lua_api::methods::{call_function_state, registry_get};
use rilua::LuaResult;
use rilua::Val;
use rilua::runtime_error;
use rilua::vm::state::LuaState;

pub const IDENTITY: &str = "__wow_seconds_formatter_identity";
pub const FORMAT_NUMBER: &str = "__wow_seconds_formatter_format_number";

pub fn is_formatter(state: &mut LuaState, object: Val) -> LuaResult<bool> {
    let validator = registry_get(state, IDENTITY);
    if validator == Val::Nil {
        return Ok(false);
    }
    match call_function_state(state, validator, &[object])? {
        Val::Bool(valid) => Ok(valid),
        _ => Err(runtime_error(
            "SecondsFormatter identity validator must return a boolean",
        )),
    }
}

/// Invoke the captured common contract with opaque input, never a public Lua override.
pub(crate) fn call_format_number(state: &mut LuaState, object: Val, input: Val) -> LuaResult<Val> {
    if !is_formatter(state, object)? {
        return Err(runtime_error("expected SecondsFormatter"));
    }
    let method = registry_get(state, FORMAT_NUMBER);
    let result = call_function_state(state, method, &[object, input])?;
    state.push(result);
    let value = rilua::table_security::unwrap_secret(state, result)?;
    state.pop();
    if !matches!(value, Val::Str(_)) {
        return Err(runtime_error(
            "SecondsFormatter FormatNumber must return a string",
        ));
    }
    Ok(result)
}
