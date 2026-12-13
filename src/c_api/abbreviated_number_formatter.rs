//! Typed 12.0.5 abbreviated formatters implementing the documented NumericFormatter interface.
mod config;
mod model;

use crate::lua_api::methods::{call_function_state, table_get, table_set_static, val_to_string};
use crate::lua_bridge::{stack_val, table_set_rust_fn_static};
use model::Breakpoint;
use rilua::table_security::{is_secret_value, unwrap_secret};
use rilua::vm::{gc::arena::GcRef, state::LuaState, table::Table, value::Userdata};
use rilua::{LuaResult, Val, runtime_error};

const METATABLE: &str = "AbbreviatedNumberFormatter";
const CONFIG_METATABLE: &str = "AbbreviateConfig";

#[derive(Clone, Debug)]
struct AbbreviatedNumberFormatter {
    rows: Vec<Breakpoint>,
}

pub(super) fn register(state: &mut LuaState, namespace: GcRef<Table>) -> LuaResult<()> {
    table_set_rust_fn_static(state, namespace, "CreateAbbreviatedNumberFormatter", create)?;
    table_set_rust_fn_static(
        state,
        namespace,
        "GetDefaultAbbreviationBreakpoints",
        get_default_breakpoints,
    )
}

fn push_formatter(state: &mut LuaState, object: AbbreviatedNumberFormatter) -> LuaResult<u32> {
    let metatable = rilua::stdlib::new_metatable(state, METATABLE)?;
    if table_get(state, Val::Table(metatable), "__index") == Val::Nil {
        table_set_static(
            state,
            Val::Table(metatable),
            "__index",
            Val::Table(metatable),
        );
        for (name, method) in [
            ("AddBreakpoint", add_breakpoint as rilua::RustFn),
            ("FormatNumber", format_number),
            ("ClearBreakpoints", clear_breakpoints),
            ("Copy", copy),
            ("GetBreakpoints", get_breakpoints),
            ("ResetBreakpoints", reset_breakpoints),
            ("SetBreakpoints", set_breakpoints),
        ] {
            table_set_rust_fn_static(state, metatable, name, method)?;
        }
    }
    let reference = state
        .gc
        .alloc_userdata(Userdata::with_metatable(Box::new(object), metatable));
    state.push(Val::Userdata(reference));
    Ok(1)
}

fn default_rows(state: &mut LuaState) -> LuaResult<Vec<Breakpoint>> {
    let getter = super::global_val(state, "GetLocale");
    let locale = call_function_state(state, getter, &[])?;
    let locale = val_to_string(state, locale)
        .ok_or_else(|| runtime_error("GetLocale must return a string"))?;
    locale_default_rows(&locale)
}

fn locale_default_rows(locale: &str) -> LuaResult<Vec<Breakpoint>> {
    match locale {
        "enUS" | "enGB" => Ok(model::english_defaults()),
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
    let result = config::write_rows(state, &rows)?;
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
#[cfg(feature = "retail-12-0-5")]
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
    let rows = config::read_rows(state, stack_val(state, 2))?;
    formatter_mut(state)?.rows = rows;
    Ok(0)
}

fn add_breakpoint(state: &mut LuaState) -> LuaResult<u32> {
    let mut rows = formatter(state, stack_val(state, 1))?.rows.clone();
    rows.push(config::read_row(state, stack_val(state, 2), false)?);
    let rows = model::sort_breakpoints(rows)?;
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
    let result = config::write_rows(state, &rows)?;
    state.push(result);
    Ok(1)
}

fn format_number(state: &mut LuaState) -> LuaResult<u32> {
    let input = stack_val(state, 2);
    let secret = is_secret_value(state, input);
    let Val::Num(number) = unwrap_secret(state, input)? else {
        return Err(runtime_error("abbreviated formatter requires a number"));
    };
    let (text, formatter_secret) = format_value(state, stack_val(state, 1), number)?;
    push_text(state, &text, secret || formatter_secret)
}

fn push_text(state: &mut LuaState, text: &str, secret: bool) -> LuaResult<u32> {
    let value = crate::lua_api::methods::create_string(state, text);
    state.push(value);
    let result = if secret {
        rilua::table_security::wrap_secret(state, value)?
    } else {
        value
    };
    state.pop();
    state.push(result);
    Ok(1)
}

/// `AbbreviateNumbers` and `AbbreviateLargeNumbers(number, options)`
/// (Retail and Forever `LocalizationDocumentation.lua:10-39`). INFERRED R88g9
/// (native evidence pending): both format with `options.breakpointData`, else
/// the default rows of `options.locale` or `GetLocale()` that
/// `CreateAbbreviatedNumberFormatter` uses. UNKNOWN precedence
/// (keep-models-86b): when `options.config` and `options.breakpointData`
/// (or `options.locale`) are both supplied, which source wins is
/// unproved; the documentation describes config as a cache, not an
/// override order. The simulator reads config first; no test asserts
/// combined-source precedence.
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

fn option_rows(state: &mut LuaState, options: Val) -> LuaResult<Vec<Breakpoint>> {
    if matches!(options, Val::Nil) {
        return default_rows(state);
    }
    let Val::Table(_) = options else {
        return Err(runtime_error("number abbreviation options must be a table"));
    };
    let stored = table_get(state, options, "config");
    if !matches!(stored, Val::Nil) {
        return config_rows(state, stored);
    }
    let data = table_get(state, options, "breakpointData");
    if !matches!(data, Val::Nil) {
        return config::read_rows(state, data);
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
    let text = model::render_number(number, row.as_ref())?;
    let Some(row) = row else {
        return Ok((text, secret));
    };
    let (suffix, suffix_secret) = row_suffix(state, &row)?;
    Ok((format!("{text}{suffix}"), secret || suffix_secret))
}

/// `AbbreviateConfig` userdata (AbbreviateConfigAPIDocumentation.lua):
/// owns copied breakpoint rows behind Get/SetAbbreviateNumberData.
/// INFERRED: rows are copied in and out; validation matches the
/// formatter breakpoint rules and a failed set keeps previous rows.
#[derive(Clone, Debug)]
struct AbbreviateConfig {
    rows: Vec<Breakpoint>,
}

pub(crate) fn register_config(state: &mut LuaState) -> LuaResult<()> {
    table_set_rust_fn_static(state, state.global, "CreateAbbreviateConfig", create_config)
}

fn push_config(state: &mut LuaState, object: AbbreviateConfig) -> LuaResult<u32> {
    let metatable = rilua::stdlib::new_metatable(state, CONFIG_METATABLE)?;
    if table_get(state, Val::Table(metatable), "__index") == Val::Nil {
        table_set_static(
            state,
            Val::Table(metatable),
            "__index",
            Val::Table(metatable),
        );
        for (name, method) in [
            (
                "GetAbbreviateNumberData",
                get_abbreviate_data as rilua::RustFn,
            ),
            ("SetAbbreviateNumberData", set_abbreviate_data),
        ] {
            table_set_rust_fn_static(state, metatable, name, method)?;
        }
    }
    let reference = state
        .gc
        .alloc_userdata(Userdata::with_metatable(Box::new(object), metatable));
    state.push(Val::Userdata(reference));
    Ok(1)
}

fn create_config(state: &mut LuaState) -> LuaResult<u32> {
    // Base Lua factory tolerated no argument (empty state); keep that
    // surface so publication probes calling CreateAbbreviateConfig()
    // still succeed. A supplied non-table still errors.
    let input = stack_val(state, 1);
    let rows = if matches!(input, Val::Nil) {
        Vec::new()
    } else {
        config::read_rows(state, input)?
    };
    push_config(state, AbbreviateConfig { rows })
}

fn abbreviate_config(state: &LuaState, value: Val) -> LuaResult<&AbbreviateConfig> {
    let Val::Userdata(reference) = value else {
        return Err(runtime_error("expected AbbreviateConfig"));
    };
    state
        .gc
        .userdata
        .get(reference)
        .and_then(|object| object.downcast_ref())
        .ok_or_else(|| runtime_error("incompatible AbbreviateConfig receiver"))
}

fn abbreviate_config_mut(state: &mut LuaState) -> LuaResult<&mut AbbreviateConfig> {
    let Val::Userdata(reference) = stack_val(state, 1) else {
        return Err(runtime_error("expected AbbreviateConfig"));
    };
    state
        .gc
        .userdata
        .get_mut(reference)
        .and_then(|object| object.downcast_mut())
        .ok_or_else(|| runtime_error("incompatible AbbreviateConfig receiver"))
}

fn get_abbreviate_data(state: &mut LuaState) -> LuaResult<u32> {
    let rows = abbreviate_config(state, stack_val(state, 1))?.rows.clone();
    let result = config::write_rows(state, &rows)?;
    state.push(result);
    Ok(1)
}

fn set_abbreviate_data(state: &mut LuaState) -> LuaResult<u32> {
    abbreviate_config(state, stack_val(state, 1))?;
    let rows = config::read_rows(state, stack_val(state, 2))?;
    abbreviate_config_mut(state)?.rows = rows;
    Ok(0)
}

fn config_rows(state: &LuaState, value: Val) -> LuaResult<Vec<Breakpoint>> {
    Ok(abbreviate_config(state, value)?.rows.clone())
}

fn row_suffix(state: &mut LuaState, row: &Breakpoint) -> LuaResult<(String, bool)> {
    if !row.global {
        return Ok((row.abbreviation.clone(), false));
    }
    let abbreviation = super::global_val(state, &row.abbreviation);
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
