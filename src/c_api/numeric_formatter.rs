//! Shared numeric formatter contract and dispatch for the common FormatNumber method.

use crate::c_api::{
    abbreviated_number_formatter, luaobject, numeric_rule_formatter, seconds_formatter,
};
use crate::lua_api::methods::{registry_get, registry_set};
use crate::lua_bridge::stack_val;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val, runtime_error};

const SHARED_FORMAT_NUMBER_KEY: &str = "__wow_numeric_formatter_format_number";

pub(crate) fn shared_format_number(state: &mut LuaState) -> Val {
    let existing = registry_get(state, SHARED_FORMAT_NUMBER_KEY);
    if existing != Val::Nil {
        return existing;
    }
    let closure = luaobject::rust_closure(
        state,
        format_number,
        "NumericFormatter.FormatNumber",
        Vec::new(),
    );
    registry_set(state, SHARED_FORMAT_NUMBER_KEY, closure);
    closure
}

fn format_number(state: &mut LuaState) -> LuaResult<u32> {
    let object = stack_val(state, 1);
    let input = stack_val(state, 2);
    let result = if seconds_formatter::is_formatter(state, object)? {
        seconds_formatter::call_format_number(state, object, input)?
    } else if abbreviated_number_formatter::is_formatter(state, object) {
        abbreviated_number_formatter::abbreviated_format_input(state, object, input)?
    } else if numeric_rule_formatter::is_formatter(state, object) {
        numeric_rule_formatter::format_stack_input(state, object)?
    } else {
        return Err(runtime_error("expected a NumericFormatter"));
    };
    state.push(result);
    Ok(1)
}
