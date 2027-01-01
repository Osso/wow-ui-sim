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
use crate::c_api::seconds_formatter;
use rilua::LuaResult;
use rilua::Val;
use rilua::vm::state::LuaState;

pub type FormatFn = fn(&mut LuaState, Val, Val) -> LuaResult<Val>;

/// The host formatter behind an authentic object. Objects that only share a
/// metatable, such as a `newproxy` copy, have none.
pub fn formatter_for(state: &mut LuaState, object: Val) -> LuaResult<Option<FormatFn>> {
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
pub fn is_formatter(state: &mut LuaState, object: Val) -> LuaResult<bool> {
    Ok(formatter_for(state, object)?.is_some())
}
