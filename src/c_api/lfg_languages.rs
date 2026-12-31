//! Group Finder language selections, independent from the mandatory locale.

use std::collections::HashMap;

use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::methods::{
    borrow_state, borrow_state_mut, create_string, create_table, table_get, table_set,
};
use crate::lua_api::state::LfgLocaleProvider;
use crate::lua_bridge::{stack_val, table_set_rust_fn_static};
use rilua::table_security::unwrap_secret;
use rilua::vm::{gc::arena::GcRef, state::LuaState, table::Table};
use rilua::{LuaResult, Val, runtime_error};

/// Preserves the existing Group Finder locale seed.
const DEFAULT_LFG_LOCALE: &str = "enUS";
const RETAIL_LOCALE_ROWS: &[(u8, &str)] = include!("../../data/lfg_locale_retail_70688.rs");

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
    // Retail 70783 LFGList.lua:2704–2724 and Classic/LFGList.lua:2046 are the consumers; no
    // generated declaration.
    if cfg!(classic_client_api) {
        return table_set_rust_fn_static(
            state,
            namespace,
            "SaveLanguageSearchFilter",
            save_selected_languages,
        );
    }
    if crate::client_profile::is_active_retail_12_1_5() {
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
    let languages = if ACTIVE == ClientProfile::Retail {
        let sim = borrow_state(state)?;
        locale_rows(
            sim.world.lfg_locale_provider.as_ref(),
            sim.world.lfg_locale_flavor,
        )
    } else {
        // UNKNOWN non-Retail provider behavior: preserve the prior default.
        vec![DEFAULT_LFG_LOCALE.into()]
    };
    let result = create_table(state);
    state.push(result);
    for (index, language) in languages.iter().enumerate() {
        let value = create_string(state, language);
        super::helpers::set_table_array(state, result, index as i64 + 1, value);
    }
    Ok(1)
}

fn locale_rows(provider: Option<&LfgLocaleProvider>, flavor: Option<u8>) -> Vec<String> {
    let rows: Vec<(u8, &str)> = match provider {
        Some(LfgLocaleProvider::Retail70688) => RETAIL_LOCALE_ROWS.to_vec(),
        Some(LfgLocaleProvider::Rows(rows)) => rows
            .iter()
            .map(|(flavor, locale)| (*flavor, locale.as_str()))
            .collect(),
        None => return Vec::new(),
    };
    rows.into_iter()
        .filter(|(row_flavor, _)| Some(*row_flavor) == flavor)
        .map(|(_, locale)| locale.to_owned())
        .collect()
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
    let candidates = selection_candidates(borrow_state(state)?.world.lfg_locale_provider.as_ref());
    let selected = read_language_selections(state, input, candidates)?;
    borrow_state_mut(state)?.lfg_language_filter = selected;
    state.push(Val::Bool(true));
    Ok(1)
}

// R88h216: the selected mask is separate from the flavor-specific menu.
fn selection_candidates(provider: Option<&LfgLocaleProvider>) -> Vec<String> {
    let mut locales: Vec<String> = RETAIL_LOCALE_ROWS
        .iter()
        .map(|(_, locale)| (*locale).into())
        .collect();
    if let Some(LfgLocaleProvider::Rows(rows)) = provider {
        locales.extend(rows.iter().map(|(_, locale)| locale.clone()));
    }
    locales.sort_unstable();
    locales.dedup();
    locales
}

fn read_language_selections(
    state: &mut LuaState,
    input: Val,
    available: Vec<String>,
) -> LuaResult<HashMap<String, bool>> {
    let mut selected = HashMap::new();
    for language in available {
        let value = table_get(state, input, &language);
        // VERIFIED R88h216: only a selected bit survives a replacement save.
        if matches!(unwrap_secret(state, value)?, Val::Bool(true)) {
            selected.insert(language, true);
        }
    }
    Ok(selected)
}
