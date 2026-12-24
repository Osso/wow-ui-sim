//! Macro C API projections backed by the shared MacroInfo rows.

use crate::c_api::helpers::ensure_namespace;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
use crate::lua_api::globals::real::macro_getters::macro_counts;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
use crate::lua_api::globals::real::macro_getters::{ACCOUNT_SLOTS, CHARACTER_SLOTS};
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
use crate::lua_api::methods::borrow_state;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
use crate::lua_api::methods::create_string;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
use crate::lua_bridge::FromStack;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
use crate::lua_bridge::TableBuilder;
#[cfg(any(
    feature = "retail-12-1-5",
    feature = "client-wowforever",
    classic_client_api
))]
use crate::lua_bridge::table_set_rust_fn_static;
use rilua::LuaResult;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
use rilua::Val;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
use rilua::runtime_error;
use rilua::vm::state::LuaState;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
use serde::Deserialize;

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
#[derive(Debug, Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
struct MacroIconCatalog {
    loose_spells: Vec<Option<String>>,
    loose_items: Vec<Option<String>>,
    spells: Vec<i32>,
    items: Vec<i32>,
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub(crate) fn register(state: &mut LuaState) -> LuaResult<()> {
    if !crate::lua_api::globals::real::macro_getters::USE_MODELED_MACRO_GETTERS {
        return Ok(());
    }
    publish_macro_constants(state)?;
    let namespace = ensure_namespace(state, "C_Macro")?;
    table_set_rust_fn_static(
        state,
        namespace,
        "SetMacroExecuteLineCallback",
        line_callback::set,
    )?;
    table_set_rust_fn_static(state, namespace, "GetNumMacros", get_num_macros)?;
    readers::register(state, namespace)
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub(crate) fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    if crate::lua_api::globals::real::macro_getters::USE_MODELED_MACRO_GETTERS {
        builder
            .set_function("SetMacroRows", set_macro_rows)?
            .set_function("SetMacroIconCatalog", set_macro_icon_catalog)
    } else {
        Ok(builder)
    }
}

/// Mists, Era and Anniversary UIMacrosDocumentation.lua: the macro window calls
/// the two readers and the chat code sets the line callback.
#[cfg(classic_client_api)]
pub(crate) fn register_classic(state: &mut LuaState) -> LuaResult<()> {
    let namespace = ensure_namespace(state, "C_Macro")?;
    table_set_rust_fn_static(
        state,
        namespace,
        "SetMacroExecuteLineCallback",
        line_callback::set,
    )?;
    icon_count::register(state, namespace)?;
    readers::register(state, namespace)
}

#[cfg(classic_client_api)]
mod icon_count;
#[cfg(not(feature = "client-wrath"))]
mod readers;

#[cfg(any(
    feature = "retail-12-1-5",
    feature = "client-wowforever",
    classic_client_api
))]
pub(crate) mod line_callback {
    use crate::lua_api::methods::{call_function_state, create_string, registry_get, registry_set};
    use crate::lua_bridge::stack_val;
    use rilua::vm::state::LuaState;
    use rilua::{LuaResult, Val, runtime_error};

    // The original manager clears the setter after capture. Root its callback for the VM lifetime.
    const KEY: &str = "__wow_macro_execute_line";

    pub(super) fn set(state: &mut LuaState) -> LuaResult<u32> {
        let callback = stack_val(state, 1);
        let clear = cfg!(feature = "client-wowforever") && matches!(callback, Val::Nil);
        if !matches!(callback, Val::Function(_)) && !clear {
            let usage = if cfg!(feature = "retail-12-1-5") {
                "Usage: C_Macro.SetMacroExecuteLineCallback(callback)"
            } else {
                "Usage: C_Macro.SetMacroExecuteLineCallback(cb)"
            };
            return Err(runtime_error(usage));
        }
        registry_set(state, KEY, callback);
        Ok(0)
    }

    pub(crate) fn dispatch_if_installed(state: &mut LuaState, line: &str) -> LuaResult<bool> {
        let callback = registry_get(state, KEY);
        if matches!(callback, Val::Nil) {
            return Ok(false);
        }
        // INFERRED on Classic: comment and directive lines are not sent either.
        let skips_comments = cfg!(any(feature = "retail-12-1-5", classic_client_api));
        if skips_comments && (line.is_empty() || line.starts_with(['#', '-'])) {
            return Ok(true);
        }
        let value = create_string(state, line);
        if cfg!(feature = "client-wowforever") {
            call_function_state(state, callback, &[value])?;
        } else {
            // W27: the installed handler is the entire line dispatch, even when it fails.
            let _ = crate::lua_api::script_helpers::protected_call_state(state, callback, &[value]);
        }
        Ok(true)
    }
}

#[cfg(feature = "client-ptr")]
pub(crate) fn register_ptr_constants(state: &mut LuaState) -> LuaResult<()> {
    publish_macro_constants(state)
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn publish_macro_constants(state: &mut LuaState) -> LuaResult<()> {
    // PTR 12.1.7.70493 and Retail MacroConstantsDocumentation.lua declare
    // MAX_ACCOUNT_MACROS=120 and MAX_CHARACTER_MACROS=30.
    let constants = ensure_namespace(state, "Constants")?;
    let macro_constants = TableBuilder::new(state)
        .set("MAX_ACCOUNT_MACROS", ACCOUNT_SLOTS as u32)?
        .set("MAX_CHARACTER_MACROS", CHARACTER_SLOTS as u32)?
        .build();
    let table = rilua::Table::from_gc_ref(constants);
    let key = create_string(state, "MacroConsts");
    table.raw_set(state, key, macro_constants)?;
    Ok(())
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn get_num_macros(state: &mut LuaState) -> LuaResult<u32> {
    let (account, character) = macro_counts(&borrow_state(state)?.macros);
    state.push(Val::Num(account as f64));
    state.push(Val::Num(character as f64));
    Ok(2)
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn set_macro_rows(state: &mut LuaState) -> LuaResult<u32> {
    let json = String::from_stack(state, 1)?;
    let rows: Vec<crate::lua_api::state::MacroInfo> = serde_json::from_str(&json)
        .map_err(|_| runtime_error("A_Admin.SetMacroRows requires a JSON array"))?;
    crate::lua_api::methods::borrow_state_mut(state)?.macros = rows;
    Ok(0)
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn set_macro_icon_catalog(state: &mut LuaState) -> LuaResult<u32> {
    let json = String::from_stack(state, 1)?;
    let catalog: MacroIconCatalog = serde_json::from_str(&json)
        .map_err(|_| runtime_error("A_Admin.SetMacroIconCatalog requires a JSON object"))?;
    let mut sim = crate::lua_api::methods::borrow_state_mut(state)?;
    sim.macro_icons.loose_spells = catalog.loose_spells;
    sim.macro_icons.loose_items = catalog.loose_items;
    sim.macro_icons.spells = catalog.spells.into();
    sim.macro_icons.items = catalog.items.into();
    Ok(0)
}
