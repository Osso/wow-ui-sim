use crate::lua_bridge::table_set_rust_fn_static;
use rilua::LuaResult;
use rilua::vm::{gc::arena::GcRef, state::LuaState, table::Table};
use sim_social::c_api::lfg_languages::read_available_languages;
use sim_social::c_api::lfg_languages::read_required_languages;
use sim_social::c_api::lfg_languages::read_selected_languages;
use sim_social::c_api::lfg_languages::save_selected_languages;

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
    if crate::client_profile::registers_retail_12_1_models() {
        super::register_namespace_function_from_r88y(
            state,
            "C_LFGList",
            "SaveLanguageSearchFilter",
            save_selected_languages,
        )?;
    } else if cfg!(group_finder_api) {
        table_set_rust_fn_static(
            state,
            namespace,
            "SaveLanguageSearchFilter",
            save_selected_languages,
        )?;
    }
    Ok(())
}
