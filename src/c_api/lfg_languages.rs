//! Group Finder language selections, independent from the mandatory locale.

use std::collections::HashMap;

use crate::lua_api::methods::{
    borrow_state, borrow_state_mut, create_string, create_table, table_get, table_set,
};
use crate::lua_bridge::{stack_val, table_set_rust_fn_static};
use rilua::table_security::unwrap_secret;
use rilua::vm::{gc::arena::GcRef, state::LuaState, table::Table};
use rilua::{LuaResult, Val, runtime_error};

/// Preserves the existing Group Finder locale seed.
const DEFAULT_LFG_LOCALE: &str = "enUS";

pub(crate) fn register(state: &mut LuaState, namespace: GcRef<Table>) -> LuaResult<()> {
    for (name, method) in [
        (
            "GetAvailableLanguageSearchFilter",
            read_available_languages as rilua::RustFn,
        ),
        ("GetLanguageSearchFilter", read_selected_languages),
        ("GetDefaultLanguageSearchFilter", read_required_languages),
    ] {
        table_set_rust_fn_static(state, namespace, name, method)?;
    }
    if crate::client_profile::is_active_retail_12_1_5() {
        // Retail 70783 LFGList.lua:2704–2724 is the consumer; no generated declaration.
        super::register_namespace_function_from_r88y(
            state,
            "C_LFGList",
            "SaveLanguageSearchFilter",
            save_selected_languages,
        )?;
    }
    Ok(())
}

fn read_available_languages(state: &mut LuaState) -> LuaResult<u32> {
    let supplied = borrow_state(state)?.world.lfg_available_languages.clone();
    let languages = std::iter::once(DEFAULT_LFG_LOCALE).chain(
        supplied
            .iter()
            .map(String::as_str)
            .filter(|&lang| lang != DEFAULT_LFG_LOCALE),
    );
    let result = create_table(state);
    state.push(result);
    for (index, language) in languages.enumerate() {
        let value = create_string(state, language);
        super::helpers::set_table_array(state, result, index as i64 + 1, value);
    }
    Ok(1)
}

fn read_selected_languages(state: &mut LuaState) -> LuaResult<u32> {
    let selected = borrow_state(state)?.lfg_language_filter.clone();
    let result = create_table(state);
    state.push(result);
    for (language, enabled) in selected {
        table_set(state, result, &language, Val::Bool(enabled));
    }
    Ok(1)
}

fn read_required_languages(state: &mut LuaState) -> LuaResult<u32> {
    let result = create_table(state);
    table_set(state, result, DEFAULT_LFG_LOCALE, Val::Bool(true));
    state.push(result);
    Ok(1)
}

fn save_selected_languages(state: &mut LuaState) -> LuaResult<u32> {
    let input = unwrap_secret(state, stack_val(state, 1))?;
    if !matches!(input, Val::Table(_)) {
        return Err(runtime_error(
            "SaveLanguageSearchFilter expects a language table",
        ));
    }
    let available = borrow_state(state)?.world.lfg_available_languages.clone();
    let selected = read_language_selections(state, input, available)?;
    borrow_state_mut(state)?.lfg_language_filter = selected;
    Ok(0)
}

fn read_language_selections(
    state: &mut LuaState,
    input: Val,
    available: Vec<String>,
) -> LuaResult<HashMap<String, bool>> {
    let mut selected = HashMap::new();
    for language in available {
        let value = table_get(state, input, &language);
        match unwrap_secret(state, value)? {
            Val::Bool(enabled) => {
                selected.insert(language, enabled);
            }
            Val::Nil => (),
            _ => {
                return Err(runtime_error(format!(
                    "language selection {language} must be boolean"
                )));
            }
        }
    }
    selected.insert(DEFAULT_LFG_LOCALE.into(), true);
    Ok(selected)
}
