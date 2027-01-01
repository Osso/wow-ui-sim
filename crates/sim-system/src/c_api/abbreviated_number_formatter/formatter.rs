//! Typed 12.0.5 abbreviated formatters implementing the documented NumericFormatter interface.
//! Wrath keeps only the AbbreviateConfig model of the parent module.
use super::model::Breakpoint;
use crate::lua_api::globals::real::unit_secret_predicates::inspect_number_argument;
use crate::lua_api::methods::table_get;
use crate::lua_api::methods::{call_function_state, val_to_string};
use crate::lua_bridge::{stack_val, table_set_rust_fn_static};
use rilua::vm::{gc::arena::GcRef, state::LuaState, table::Table};
use rilua::{LuaResult, Val, runtime_error};
use sim_base::c_api::abbreviated_number_formatter::formatter::AbbreviatedNumberFormatter;
use sim_base::c_api::abbreviated_number_formatter::formatter::format_rows;
use sim_base::c_api::abbreviated_number_formatter::formatter::formatted_value;
use sim_base::c_api::abbreviated_number_formatter::formatter::formatter;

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

fn push_text(state: &mut LuaState, text: &str, secret: bool) -> LuaResult<u32> {
    let value = formatted_value(state, text, secret)?;
    state.push(value);
    Ok(1)
}

/// `AbbreviateNumbers` and `AbbreviateLargeNumbers(number, options)`
/// (`LocalizationDocumentation.lua:10-39` on every client but Wrath).
/// VERIFIED precedence (keepmodels86 answer:17): reference (config
/// userdata slot) > inline string options > locale option (value 12
/// does not override) > current-locale builtins. The "reference"
/// field's identification as the AbbreviateConfig slot is INFERRED
/// (answer:17); the simulator reads the documented `config` field
/// first. `AbbreviateLargeNumbers` passes the whole options struct
/// to the formatter; its internal precedence is UNKNOWN (answer:17).
/// INFERRED R88g9: otherwise `options.breakpointData`, else the
/// default rows of `options.locale` or `GetLocale()`.
pub(crate) fn abbreviate_number(state: &mut LuaState) -> LuaResult<u32> {
    let input = stack_val(state, 1);
    let Some((number, secret)) = inspect_number_argument(state, input) else {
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
