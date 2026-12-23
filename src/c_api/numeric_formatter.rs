//! Shared numeric formatter contract and dispatch for the common FormatNumber method.

#[cfg(any(
    feature = "retail-12-0-5",
    feature = "client-wowforever",
    feature = "client-mists",
    feature = "client-era",
    feature = "client-anniversary"
))]
use crate::c_api::abbreviated_number_formatter;
#[cfg(any(
    feature = "numeric-rule-formatters",
    feature = "client-mists",
    feature = "client-era",
    feature = "client-anniversary"
))]
use crate::c_api::numeric_rule_formatter;
use crate::c_api::{luaobject, seconds_formatter};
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

type FormatFn = fn(&mut LuaState, Val, Val) -> LuaResult<Val>;

/// The host formatter behind an authentic object. Objects that only share a
/// metatable, such as a `newproxy` copy, have none.
fn formatter_for(state: &mut LuaState, object: Val) -> LuaResult<Option<FormatFn>> {
    if seconds_formatter::is_formatter(state, object)? {
        return Ok(Some(seconds_formatter::call_format_number));
    }
    #[cfg(any(
        feature = "retail-12-0-5",
        feature = "client-wowforever",
        feature = "client-mists",
        feature = "client-era",
        feature = "client-anniversary"
    ))]
    if abbreviated_number_formatter::is_formatter(state, object) {
        return Ok(Some(abbreviated_number_formatter::abbreviated_format_input));
    }
    #[cfg(any(
        feature = "numeric-rule-formatters",
        feature = "client-mists",
        feature = "client-era",
        feature = "client-anniversary"
    ))]
    if numeric_rule_formatter::is_formatter(state, object) {
        return Ok(Some(|state, object, _| {
            numeric_rule_formatter::format_stack_input(state, object)
        }));
    }
    Ok(None)
}

#[cfg(feature = "aura-containers")]
pub(crate) fn is_formatter(state: &mut LuaState, object: Val) -> LuaResult<bool> {
    Ok(formatter_for(state, object)?.is_some())
}

fn format_number(state: &mut LuaState) -> LuaResult<u32> {
    let object = stack_val(state, 1);
    let input = stack_val(state, 2);
    let format = formatter_for(state, object)?
        .ok_or_else(|| runtime_error("expected a NumericFormatter"))?;
    let result = format(state, object, input)?;
    state.push(result);
    Ok(1)
}
