//! `C_LFGList` namespace — Group Finder search, category, and activity APIs.
//!
//! Backed by `SimState::lfg_category_info`, `lfg_activity_groups`,
//! `lfg_activities`, and `world.premade_listings`.

use crate::c_api::c_lfg_list_active_entry as active_entry;
use sim_social::lua_api::globals::lfg_list::ensure_c_lfg_list_table;
use sim_social::lua_api::globals::lfg_list::get_filtered_search_results;
use sim_social::lua_api::globals::lfg_list::get_group_leaver_counts_by_role;
use sim_social::lua_api::globals::lfg_list::get_search_result_encounter_info;
use sim_social::lua_api::globals::lfg_list::get_search_result_info;
use sim_social::lua_api::globals::lfg_list::get_search_result_member_counts;
use sim_social::lua_api::globals::lfg_list::get_search_results;
use sim_social::lua_api::globals::lfg_list::has_search_result_info;
use sim_social::lua_api::globals::lfg_list::register_capability_methods;
use sim_social::lua_api::globals::lfg_list::register_invite_methods;
use sim_social::lua_api::globals::lfg_list::register_lfg_list_methods;
use sim_social::lua_api::globals::lfg_list::register_listing_methods;
#[cfg(any(modern_retail_api, classic_client_api))]
use sim_social::lua_api::globals::lfg_list::register_member_methods;
use sim_social::lua_api::globals::lfg_list::register_quest_and_report_methods;
use sim_social::lua_api::globals::lfg_list::request_available_activities;
pub(crate) mod catalog;
mod counts;

use crate::lua_bridge::table_set_rust_fn_static;
pub use counts::{admin_set_applicant_counts, admin_set_application_counts};
use rilua::LuaResult;
use rilua::vm::gc::arena::GcRef;
use rilua::vm::state::LuaState;
use rilua::vm::table::Table;

fn register_search_methods(state: &mut LuaState, table_ref: GcRef<Table>) -> LuaResult<()> {
    register_lfg_list_methods(
        state,
        table_ref,
        &[
            ("GetSearchResultInfo", get_search_result_info),
            ("HasSearchResultInfo", has_search_result_info),
            ("GetSearchResults", get_search_results),
            ("GetFilteredSearchResults", get_filtered_search_results),
            (
                "GetSearchResultMemberCounts",
                get_search_result_member_counts,
            ),
            (
                "GetGroupLeaverCountsByRole",
                get_group_leaver_counts_by_role,
            ),
            ("Search", crate::c_api::c_lfg_list_search::search),
            (
                "GetSearchResultEncounterInfo",
                get_search_result_encounter_info,
            ),
        ],
    )?;
    if crate::client_profile::ACTIVE != crate::client_profile::ClientProfile::Wrath {
        register_lfg_list_methods(
            state,
            table_ref,
            &[
                (
                    "ClearSearchTextFields",
                    crate::c_api::c_lfg_list_search::clear_search_text_fields,
                ),
                (
                    "SetSearchToActivity",
                    crate::c_api::c_lfg_list_search::set_search_to_activity,
                ),
                (
                    "SetSearchToQuestID",
                    crate::c_api::c_lfg_list_search::set_search_to_quest,
                ),
            ],
        )?;
        table_set_rust_fn_static(
            state,
            table_ref,
            "ClearSearchResults",
            crate::c_api::c_lfg_list_search::clear_search_results,
        )?;
    }
    Ok(())
}

fn register_activity_methods(state: &mut LuaState, table_ref: GcRef<Table>) -> LuaResult<()> {
    if cfg!(group_finder_api) {
        crate::c_api::c_lfg_list_creation::register_editor_methods(state)?;
    }
    register_lfg_list_methods(
        state,
        table_ref,
        &[
            ("GetActivityInfoTable", catalog::get_activity_info_table),
            ("GetAvailableCategories", catalog::get_available_categories),
            ("GetLfgCategoryInfo", catalog::get_lfg_category_info),
            (
                "GetAvailableActivityGroups",
                catalog::get_available_activity_groups,
            ),
            ("GetAvailableActivities", catalog::get_available_activities),
            ("GetActivityGroupInfo", catalog::get_activity_group_info),
            ("GetActivityFullName", catalog::get_activity_full_name),
            ("GetPlaystyleString", catalog::get_playstyle_string),
        ],
    )
}

fn register_filter_methods(state: &mut LuaState, table_ref: GcRef<Table>) -> LuaResult<()> {
    crate::c_api::lfg_languages::register(state, table_ref)?;
    register_lfg_list_methods(
        state,
        table_ref,
        &[
            ("GetAdvancedFilter", catalog::get_advanced_filter),
            (
                "SaveAdvancedFilter",
                crate::c_api::c_lfg_list_filter::save_advanced_filter,
            ),
        ],
    )
}

pub fn register_all(lua: &mut rilua::Lua) -> LuaResult<()> {
    use rilua::LuaApiMut;
    let state = lua.state_mut();
    let table_ref = ensure_c_lfg_list_table(state);
    register_search_methods(state, table_ref)?;
    register_quest_and_report_methods(state, table_ref)?;
    register_listing_methods(state, table_ref)?;
    register_capability_methods(state, table_ref)?;
    register_activity_methods(state, table_ref)?;
    register_filter_methods(state, table_ref)?;
    if cfg!(modern_retail_api) {
        register_scenario_methods(state, table_ref)?;
    }
    if cfg!(group_finder_api) {
        register_invite_methods(state, table_ref)?;
    }
    // Retail, and every client that ships the Vanilla-style listing frame.
    if crate::client_profile::ACTIVE.uses_retail_model()
        || crate::c_api::c_lfg_list_roles::has_solo_roles()
    {
        register_creation_methods(state, table_ref)?;
    }
    #[cfg(any(modern_retail_api, classic_client_api))]
    register_member_methods(state, table_ref)?;
    crate::c_api::c_lfg_list_applicants::register(state)
}

fn register_creation_methods(state: &mut LuaState, table_ref: GcRef<Table>) -> LuaResult<()> {
    use crate::c_api::c_lfg_list_creation as creation;
    register_lfg_list_methods(
        state,
        table_ref,
        &[
            (
                "ClearApplicationTextFields",
                creation::clear_application_text_fields,
            ),
            (
                "ClearCreationTextFields",
                creation::clear_creation_text_fields,
            ),
            (
                "CopyActiveEntryInfoToCreationFields",
                creation::copy_active_entry_info_to_creation_fields,
            ),
            ("RequestAvailableActivities", request_available_activities),
        ],
    )
}

fn register_scenario_methods(state: &mut LuaState, table_ref: GcRef<Table>) -> LuaResult<()> {
    use crate::c_api::c_lfg_list_search as search;
    register_lfg_list_methods(
        state,
        table_ref,
        &[
            (
                "CreateScenarioListing",
                active_entry::create_scenario_listing,
            ),
            ("SetSearchToScenarioID", search::set_search_to_scenario),
        ],
    )
}
