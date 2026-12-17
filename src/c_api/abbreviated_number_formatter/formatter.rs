//! Typed 12.0.5 abbreviated formatters implementing the documented NumericFormatter interface.
//! Compiled only where the formatter registration runs (retail-12-0-5 epoch
//! and Forever); other profiles keep only the AbbreviateConfig model in
//! the parent module, whose factory registration is unconditional.
use super::model::Breakpoint;
#[cfg(any(feature = "retail-12-0-5", feature = "client-wowforever"))]
use crate::lua_api::methods::table_get;
use crate::lua_api::methods::{call_function_state, val_to_string};
use crate::lua_bridge::{stack_val, table_set_rust_fn_static};
use rilua::table_security::{is_secret_value, unwrap_secret};
use rilua::vm::{gc::arena::GcRef, state::LuaState, table::Table};
use rilua::{LuaResult, Val, runtime_error};

#[derive(Clone, Debug)]
struct AbbreviatedNumberFormatter {
    rows: Vec<Breakpoint>,
}

pub(crate) fn register(state: &mut LuaState, namespace: GcRef<Table>) -> LuaResult<()> {
    table_set_rust_fn_static(state, namespace, "CreateAbbreviatedNumberFormatter", create)?;
    table_set_rust_fn_static(
        state,
        namespace,
        "GetDefaultAbbreviationBreakpoints",
        get_default_breakpoints,
    )
}

fn push_formatter(state: &mut LuaState, object: AbbreviatedNumberFormatter) -> LuaResult<u32> {
    if let Some(prepared) =
        crate::c_api::luaobject::prepare_type(state, "AbbreviatedNumberFormatter")?
    {
        for (name, method) in [
            ("AddBreakpoint", add_breakpoint as rilua::RustFn),
            ("ClearBreakpoints", clear_breakpoints),
            ("Copy", copy),
            ("GetBreakpoints", get_breakpoints),
            ("ResetBreakpoints", reset_breakpoints),
            ("SetBreakpoints", set_breakpoints),
        ] {
            table_set_rust_fn_static(state, prepared.methods, name, method)?;
        }
        let shared = crate::c_api::numeric_formatter::shared_format_number(state);
        crate::lua_api::methods::table_set_static(
            state,
            Val::Table(prepared.methods),
            "FormatNumber",
            shared,
        );
    }
    let object =
        crate::c_api::luaobject::allocate_object(state, "AbbreviatedNumberFormatter", object)?;
    state.push(object);
    Ok(1)
}

fn default_rows(state: &mut LuaState) -> LuaResult<Vec<Breakpoint>> {
    let getter = super::super::global_val(state, "GetLocale");
    let locale = call_function_state(state, getter, &[])?;
    let locale = val_to_string(state, locale)
        .ok_or_else(|| runtime_error("GetLocale must return a string"))?;
    locale_default_rows(&locale)
}

fn locale_default_rows(locale: &str) -> LuaResult<Vec<Breakpoint>> {
    match locale {
        "enUS" | "enGB" => Ok(english_defaults()),
        _ => Err(runtime_error(format!(
            "abbreviation defaults are not modeled for locale {locale}"
        ))),
    }
}

/// The breakpoints new formatters start from; nil locale means `GetLocale()`.
/// INFERRED: WowLocale arguments are locale strings such as "enUS".
fn get_default_breakpoints(state: &mut LuaState) -> LuaResult<u32> {
    let rows = match stack_val(state, 1) {
        Val::Nil => default_rows(state)?,
        locale @ Val::Str(_) => {
            let locale = val_to_string(state, locale)
                .ok_or_else(|| runtime_error("locale must be a UTF-8 string"))?;
            locale_default_rows(&locale)?
        }
        _ => return Err(runtime_error("locale must be a string or nil")),
    };
    let result = super::config::write_rows(state, &rows)?;
    state.push(result);
    Ok(1)
}

fn create(state: &mut LuaState) -> LuaResult<u32> {
    let rows = default_rows(state)?;
    push_formatter(state, AbbreviatedNumberFormatter { rows })
}

fn formatter(state: &LuaState, value: Val) -> LuaResult<&AbbreviatedNumberFormatter> {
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

fn formatter_mut(state: &mut LuaState) -> LuaResult<&mut AbbreviatedNumberFormatter> {
    let Val::Userdata(reference) = stack_val(state, 1) else {
        return Err(runtime_error("expected AbbreviatedNumberFormatter"));
    };
    state
        .gc
        .userdata
        .get_mut(reference)
        .and_then(|object| object.downcast_mut())
        .ok_or_else(|| runtime_error("incompatible AbbreviatedNumberFormatter receiver"))
}

fn set_breakpoints(state: &mut LuaState) -> LuaResult<u32> {
    formatter(state, stack_val(state, 1))?;
    let rows = super::config::read_rows(state, stack_val(state, 2))?;
    formatter_mut(state)?.rows = rows;
    Ok(0)
}

fn add_breakpoint(state: &mut LuaState) -> LuaResult<u32> {
    let mut rows = formatter(state, stack_val(state, 1))?.rows.clone();
    rows.push(super::config::read_row(state, stack_val(state, 2), false)?);
    let rows = super::model::sort_breakpoints(rows)?;
    formatter_mut(state)?.rows = rows;
    Ok(0)
}

fn clear_breakpoints(state: &mut LuaState) -> LuaResult<u32> {
    formatter_mut(state)?.rows.clear();
    Ok(0)
}

fn reset_breakpoints(state: &mut LuaState) -> LuaResult<u32> {
    formatter(state, stack_val(state, 1))?;
    let rows = default_rows(state)?;
    formatter_mut(state)?.rows = rows;
    Ok(0)
}

fn copy(state: &mut LuaState) -> LuaResult<u32> {
    let copied = formatter(state, stack_val(state, 1))?.clone();
    push_formatter(state, copied)
}

fn get_breakpoints(state: &mut LuaState) -> LuaResult<u32> {
    let rows = formatter(state, stack_val(state, 1))?.rows.clone();
    let result = super::config::write_rows(state, &rows)?;
    state.push(result);
    Ok(1)
}

pub(crate) fn format_input(state: &mut LuaState, object: Val, input: Val) -> LuaResult<Val> {
    let secret = is_secret_value(state, input);
    let Val::Num(number) = unwrap_secret(state, input)? else {
        return Err(runtime_error("abbreviated formatter requires a number"));
    };
    let (text, formatter_secret) = format_value(state, object, number)?;
    formatted_value(state, &text, secret || formatter_secret)
}

fn formatted_value(state: &mut LuaState, text: &str, secret: bool) -> LuaResult<Val> {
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

#[cfg(any(feature = "retail-12-0-5", feature = "client-wowforever"))]
fn push_text(state: &mut LuaState, text: &str, secret: bool) -> LuaResult<u32> {
    let value = formatted_value(state, text, secret)?;
    state.push(value);
    Ok(1)
}

/// `AbbreviateNumbers` and `AbbreviateLargeNumbers(number, options)`
/// (Retail and Forever `LocalizationDocumentation.lua:10-39`).
/// VERIFIED precedence (keepmodels86 answer:17): reference (config
/// userdata slot) > inline string options > locale option (value 12
/// does not override) > current-locale builtins. The "reference"
/// field's identification as the AbbreviateConfig slot is INFERRED
/// (answer:17); the simulator reads the documented `config` field
/// first. `AbbreviateLargeNumbers` passes the whole options struct
/// to the formatter; its internal precedence is UNKNOWN (answer:17).
/// INFERRED R88g9: otherwise `options.breakpointData`, else the
/// default rows of `options.locale` or `GetLocale()`.
#[cfg(any(feature = "retail-12-0-5", feature = "client-wowforever"))]
pub(crate) fn abbreviate_number(state: &mut LuaState) -> LuaResult<u32> {
    let input = stack_val(state, 1);
    let secret = is_secret_value(state, input);
    let Val::Num(number) = unwrap_secret(state, input)? else {
        return Err(runtime_error("number abbreviation requires a number"));
    };
    let rows = option_rows(state, stack_val(state, 2))?;
    let (text, rows_secret) = format_rows(state, &rows, number)?;
    push_text(state, &text, secret || rows_secret)
}

#[cfg(any(feature = "retail-12-0-5", feature = "client-wowforever"))]
fn option_rows(state: &mut LuaState, options: Val) -> LuaResult<Vec<Breakpoint>> {
    if matches!(options, Val::Nil) {
        return default_rows(state);
    }
    let Val::Table(_) = options else {
        return Err(runtime_error("number abbreviation options must be a table"));
    };
    let stored = table_get(state, options, "config");
    if !matches!(stored, Val::Nil) {
        return super::config_rows(state, stored);
    }
    let data = table_get(state, options, "breakpointData");
    if !matches!(data, Val::Nil) {
        return super::config::read_rows(state, data);
    }
    match table_get(state, options, "locale") {
        Val::Nil => default_rows(state),
        locale => {
            let locale = val_to_string(state, locale)
                .ok_or_else(|| runtime_error("options.locale must be a string"))?;
            locale_default_rows(&locale)
        }
    }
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

fn format_rows(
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

fn english_defaults() -> Vec<Breakpoint> {
    [(1000.0, "k"), (1_000_000.0, "m"), (1_000_000_000.0, "b")]
        .into_iter()
        .flat_map(|(magnitude, suffix)| {
            [
                (magnitude, magnitude / 10.0, 10.0),
                (magnitude * 10.0, magnitude, 1.0),
            ]
            .map(|(threshold, significand, fraction)| Breakpoint {
                threshold,
                abbreviation: suffix.to_owned(),
                significand,
                fraction,
                global: false,
                secret: false,
            })
        })
        .collect()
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
