//! AbbreviateConfig userdata plus, on retail-12-0-5/Forever, the typed
//! abbreviated-number formatter (see `formatter` submodule).
mod config;
mod model;

#[cfg(feature = "retail-12-0-5")]
pub(crate) use formatter::is_formatter;
#[cfg(any(feature = "retail-12-0-5", feature = "client-wowforever"))]
pub(crate) use formatter::{abbreviate_number, format_value, register};
#[cfg(any(feature = "retail-12-0-5", feature = "client-wowforever"))]
mod formatter;

use crate::lua_api::methods::{table_get, table_set_static, val_to_string};
use crate::lua_bridge::{stack_val, table_set_rust_fn_static};
use model::Breakpoint;
use rilua::table_security::{is_secret_value, unwrap_secret};
use rilua::vm::{state::LuaState, value::Userdata};
use rilua::{LuaResult, Val, runtime_error};

const CONFIG_METATABLE: &str = "AbbreviateConfig";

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

#[cfg(any(feature = "retail-12-0-5", feature = "client-wowforever"))]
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
