//! Documented 12.0.5 duration Format* consumers and trusted NumericFormatter dispatch.
use super::core::{Query, inspect_duration};
use super::{install_method, require_duration};
use crate::loader::stack_taint::with_secure_stack;
use crate::lua_bridge::stack_val;
use rilua::table_security::is_secret_value;
use rilua::table_security::unwrap_secret;
use rilua::table_security::wrap_host_secret_number;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val, runtime_error};
pub(crate) use sim_base::lua_api::globals::lua_duration_object::formatting::format_number;
pub(crate) use sim_base::lua_api::globals::lua_duration_object::formatting::identify_formatter;

fn format_duration(state: &mut LuaState, kind: Query) -> LuaResult<u32> {
    let object = require_duration(state, 1)?;
    let formatter_input = stack_val(state, 2);
    let modifier_input = stack_val(state, 3);
    let secret = super::duration_has_secret_values(state, object)
        || is_secret_value(state, formatter_input)
        || is_secret_value(state, modifier_input);
    let formatter = unwrap_secret(state, formatter_input)?;
    let formatter_kind = identify_formatter(state, formatter)?;
    let modifier = match unwrap_secret(state, modifier_input)? {
        Val::Nil => 0,
        Val::Num(number) => number as i32,
        _ => return Err(runtime_error("unknown DurationTimeModifier")),
    };
    let number = inspect_duration(state, object, kind, modifier)?;
    let input = if secret {
        wrap_host_secret_number(state, number)
    } else {
        Val::Num(number)
    };
    state.push(input);
    // The client formats natively: the secret number is not an argument of the calling add-on.
    let output = if secret {
        with_secure_stack(state, |state| {
            format_number(state, formatter_kind, formatter, input)
        })?
    } else {
        format_number(state, formatter_kind, formatter, input)?
    };
    state.pop();
    state.push(output);
    Ok(1)
}

pub(super) fn register(state: &mut LuaState, methods: Val) {
    let formats: [(&str, rilua::RustFn); 3] = [
        ("FormatElapsedDuration", |s| {
            format_duration(s, Query::Elapsed)
        }),
        ("FormatRemainingDuration", |s| {
            format_duration(s, Query::Remaining)
        }),
        ("FormatTotalDuration", |s| format_duration(s, Query::Total)),
    ];
    for (name, method) in formats {
        install_method(state, methods, name, name, method);
    }
}
