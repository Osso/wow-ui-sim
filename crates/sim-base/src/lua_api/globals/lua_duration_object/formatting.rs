use crate::c_api::{abbreviated_number_formatter, seconds_formatter};
use crate::lua_api::methods::create_string;
use rilua::table_security::is_secret_value;
use rilua::table_security::unwrap_secret;
use rilua::table_security::wrap_host_secret_string;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val, runtime_error};

#[derive(Clone, Copy)]
pub enum FormatterKind {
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

pub fn identify_formatter(state: &mut LuaState, object: Val) -> LuaResult<FormatterKind> {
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

pub fn format_number(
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
