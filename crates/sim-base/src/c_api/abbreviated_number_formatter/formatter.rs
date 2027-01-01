//! Typed 12.0.5 abbreviated formatters implementing the documented NumericFormatter interface.
//! Wrath keeps only the AbbreviateConfig model of the parent module.
use super::model::Breakpoint;
use crate::lua_api::methods::val_to_string;
use rilua::table_security::{is_secret_value, unwrap_secret};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val, runtime_error};

#[derive(Clone, Debug)]
pub struct AbbreviatedNumberFormatter {
    pub rows: Vec<Breakpoint>,
}

pub fn formatter(state: &LuaState, value: Val) -> LuaResult<&AbbreviatedNumberFormatter> {
    let Val::Userdata(reference) = value else {
        return Err(runtime_error("expected AbbreviatedNumberFormatter"));
    };
    state
        .gc
        .userdata
        .get(reference)
        .and_then(|object| object.downcast_ref())
        .ok_or_else(|| runtime_error("incompatible AbbreviatedNumberFormatter receiver"))
}

/// Test actual host-owned identity without consulting Lua methods or metatables.
pub(crate) fn is_formatter(state: &LuaState, object: Val) -> bool {
    formatter(state, object).is_ok()
}

pub(crate) fn format_input(state: &mut LuaState, object: Val, input: Val) -> LuaResult<Val> {
    let secret = is_secret_value(state, input);
    let Val::Num(number) = unwrap_secret(state, input)? else {
        return Err(runtime_error("abbreviated formatter requires a number"));
    };
    let (text, formatter_secret) = format_value(state, object, number)?;
    formatted_value(state, &text, secret || formatter_secret)
}

pub fn formatted_value(state: &mut LuaState, text: &str, secret: bool) -> LuaResult<Val> {
    let value = crate::lua_api::methods::create_string(state, text);
    state.push(value);
    let result = if secret {
        rilua::table_security::wrap_secret(state, value)?
    } else {
        value
    };
    state.pop();
    Ok(result)
}

/// Host-only NumericFormatter dispatch. Neither receiver nor decoded inputs reach Lua callbacks.
pub(crate) fn format_value(
    state: &mut LuaState,
    object: Val,
    number: f64,
) -> LuaResult<(String, bool)> {
    let rows = formatter(state, object)?.rows.clone();
    format_rows(state, &rows, number)
}

pub fn format_rows(
    state: &mut LuaState,
    rows: &[Breakpoint],
    number: f64,
) -> LuaResult<(String, bool)> {
    let secret = rows.iter().any(|row| row.secret);
    if secret && !rilua::api::state_is_secure(state) {
        return Err(runtime_error(
            "secret formatter configuration requires an untainted caller",
        ));
    }
    let end = rows.partition_point(|row| row.threshold <= number.abs());
    let row = end
        .checked_sub(1)
        .and_then(|index| rows.get(index))
        .cloned();
    let text = render_number(number, row.as_ref())?;
    let Some(row) = row else {
        return Ok((text, secret));
    };
    let (suffix, suffix_secret) = row_suffix(state, &row)?;
    Ok((format!("{text}{suffix}"), secret || suffix_secret))
}

fn render_number(number: f64, row: Option<&Breakpoint>) -> LuaResult<String> {
    if !number.is_finite() {
        return Err(runtime_error(
            "abbreviated formatter requires a finite number",
        ));
    }
    let Some(row) = row else {
        return Ok(number.to_string());
    };
    // Structure docs' 1234 -> 1.2k and 12345 -> 12k imply truncation.
    let units = (number.abs() / row.significand).floor();
    let rounded = units / row.fraction;
    let signed = if number < 0.0 { -rounded } else { rounded };
    Ok(signed.to_string())
}

fn row_suffix(state: &mut LuaState, row: &Breakpoint) -> LuaResult<(String, bool)> {
    if !row.global {
        return Ok((row.abbreviation.clone(), false));
    }
    let abbreviation = super::super::global_val(state, &row.abbreviation);
    let secret = is_secret_value(state, abbreviation);
    let abbreviation = unwrap_secret(state, abbreviation)?;
    let Val::Str(_) = abbreviation else {
        return Err(runtime_error(format!(
            "abbreviation global {} must be a string",
            row.abbreviation
        )));
    };
    let suffix = val_to_string(state, abbreviation)
        .ok_or_else(|| runtime_error("abbreviation global must be UTF-8"))?;
    Ok((suffix, secret))
}
