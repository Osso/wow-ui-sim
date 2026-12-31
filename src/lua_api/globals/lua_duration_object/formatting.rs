//! Documented 12.0.5 duration Format* consumers and trusted NumericFormatter dispatch.
use super::core::{Query, inspect_duration};
use super::{install_method, require_duration};
use crate::c_api::{abbreviated_number_formatter, seconds_formatter};
use crate::loader::stack_taint::with_secure_stack;
use crate::lua_api::methods::create_string;
use crate::lua_bridge::stack_val;
use rilua::table_security::{
    is_secret_value, unwrap_secret, wrap_host_secret_number, wrap_host_secret_string,
};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val, runtime_error};

#[derive(Clone, Copy)]
pub(crate) enum FormatterKind {
    Abbreviated,
    #[cfg(any(
        feature = "numeric-rule-formatters",
        feature = "client-mists",
        feature = "client-era",
        feature = "client-anniversary"
    ))]
    NumericRule,
    Seconds,
}

pub(crate) fn identify_formatter(state: &mut LuaState, object: Val) -> LuaResult<FormatterKind> {
    if abbreviated_number_formatter::is_formatter(state, object) {
        return Ok(FormatterKind::Abbreviated);
    }
    #[cfg(any(
        feature = "numeric-rule-formatters",
        feature = "client-mists",
        feature = "client-era",
        feature = "client-anniversary"
    ))]
    if crate::c_api::numeric_rule_formatter::is_formatter(state, object) {
        return Ok(FormatterKind::NumericRule);
    }
    if seconds_formatter::is_formatter(state, object)? {
        return Ok(FormatterKind::Seconds);
    }
    Err(runtime_error("expected a known NumericFormatter object"))
}

fn native_text(state: &mut LuaState, text: &str, secret: bool) -> Val {
    if secret {
        wrap_host_secret_string(state, text)
    } else {
        create_string(state, text)
    }
}

pub(crate) fn format_number(
    state: &mut LuaState,
    kind: FormatterKind,
    object: Val,
    input: Val,
) -> LuaResult<Val> {
    match kind {
        FormatterKind::Abbreviated => {
            let (number, secret) = read_number(state, input)?;
            let (text, configuration_secret) =
                abbreviated_number_formatter::format_value(state, object, number)?;
            Ok(native_text(state, &text, secret || configuration_secret))
        }
        #[cfg(any(
            feature = "numeric-rule-formatters",
            feature = "client-mists",
            feature = "client-era",
            feature = "client-anniversary"
        ))]
        FormatterKind::NumericRule => {
            let (number, secret) = read_number(state, input)?;
            let result = crate::c_api::numeric_rule_formatter::format_value(state, object, number)?;
            let text = crate::lua_api::methods::val_to_string(state, result)
                .ok_or_else(|| runtime_error("NumericFormatter must return a string"))?;
            Ok(native_text(state, &text, secret))
        }
        // This private Lua implementation receives the opaque input unchanged.
        FormatterKind::Seconds => seconds_formatter::call_format_number(state, object, input),
    }
}

fn read_number(state: &LuaState, input: Val) -> LuaResult<(f64, bool)> {
    match unwrap_secret(state, input)? {
        Val::Num(number) => Ok((number, is_secret_value(state, input))),
        _ => Err(runtime_error("NumericFormatter requires a number")),
    }
}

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
