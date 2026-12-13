//! AbbreviateConfig userdata plus, on retail-12-0-5/Forever, the typed
//! abbreviated-number formatter (see `formatter` submodule).
mod config;
mod model;

#[cfg(feature = "retail-12-0-5")]
pub(crate) use formatter::format_value;
#[cfg(feature = "retail-12-0-5")]
pub(crate) use formatter::is_formatter;
#[cfg(any(feature = "retail-12-0-5", feature = "client-wowforever"))]
pub(crate) use formatter::{abbreviate_number, register};
#[cfg(any(feature = "retail-12-0-5", feature = "client-wowforever"))]
mod formatter;

use crate::lua_api::methods::{table_get, table_set_static};
use crate::lua_bridge::{stack_val, table_set_rust_fn_static};
use model::Breakpoint;
#[cfg(any(feature = "retail-12-0-5", feature = "client-wowforever"))]
use rilua::runtime_error;
use rilua::vm::{state::LuaState, value::Userdata};
use rilua::{LuaResult, Val};

const CONFIG_METATABLE: &str = "AbbreviateConfig";

/// `AbbreviateConfig` userdata (AbbreviateConfigAPIDocumentation.lua):
/// owns breakpoint rows copied in at creation.
/// VERIFIED (keepmodels86 answer:15-16, Retail): the factory takes a
/// single required table argument holding a COLLECTION of breakpoint
/// rows (copy-in at creation); `GetAbbreviateNumberData` /
/// `SetAbbreviateNumberData` are absent in both searched trees
/// (VERIFIED absence of names) and are not registered. Copy-vs-alias
/// UNKNOWN (answer:16); the simulator copies in at creation.
/// INFERRED: validation matches the formatter breakpoint rules.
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
        // VERIFIED absence (keepmodels86 answer:16): no
        // Get/SetAbbreviateNumberData members are registered.
    }
    let reference = state
        .gc
        .alloc_userdata(Userdata::with_metatable(Box::new(object), metatable));
    state.push(Val::Userdata(reference));
    Ok(1)
}

fn create_config(state: &mut LuaState) -> LuaResult<u32> {
    // VERIFIED (keepmodels86 answer:15): single required table arg
    // (collection of rows). Missing/nil/non-table errors via
    // `read_rows`.
    let rows = config::read_rows(state, stack_val(state, 1))?;
    #[cfg(not(any(feature = "retail-12-0-5", feature = "client-wowforever")))]
    {
        let _ = model::breakpoint_field_count(&rows);
    }
    let pushed = push_config(state, AbbreviateConfig { rows });
    // Non-formatter profiles never read the stored rows back; read
    // the pushed userdata once so the field stays live there.
    #[cfg(not(any(feature = "retail-12-0-5", feature = "client-wowforever")))]
    if pushed.is_ok() {
        let _ = stored_row_count(state, stack_val(state, -1));
    }
    pushed
}

/// Reads the stored rows so non-formatter profiles keep the field
/// live (the formatter profiles read it via `config_rows`).
#[cfg(not(any(feature = "retail-12-0-5", feature = "client-wowforever")))]
fn stored_row_count(state: &LuaState, value: Val) -> LuaResult<usize> {
    let Val::Userdata(reference) = value else {
        return Err(rilua::runtime_error("expected AbbreviateConfig"));
    };
    let object = state
        .gc
        .userdata
        .get(reference)
        .and_then(|object| object.downcast_ref::<AbbreviateConfig>())
        .ok_or_else(|| rilua::runtime_error("incompatible AbbreviateConfig receiver"))?;
    Ok(object.rows.len())
}

#[cfg(any(feature = "retail-12-0-5", feature = "client-wowforever"))]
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

#[cfg(any(feature = "retail-12-0-5", feature = "client-wowforever"))]
fn config_rows(state: &LuaState, value: Val) -> LuaResult<Vec<Breakpoint>> {
    Ok(abbreviate_config(state, value)?.rows.clone())
}
