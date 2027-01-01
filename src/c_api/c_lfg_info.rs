//! `C_LFGInfo` probe surface backed by `SimState.lfg_category_info` and
//! `SimState.lfg_active_categories`.
//!
//! Migrates 4 entries off the namespace stub tables:
//!
//! - Group Finder and Dungeon Finder project separate supplied denial reasons.
//! - `C_LFGInfo.GetLFGCategoryInfo(categoryID)` — returns a table with
//!   `name` and `order` fields from `lfg_category_info`, or nil for
//!   unknown categories.
//! - `C_LFGInfo.GetSystemPanelData()` — returns a minimal table with
//!   `isAvailable = true` and `isAvailableAndEnabled = true`.
//! - `C_LFGInfo.IsLFGModeActiveForCategory(categoryID)` — returns true
//!   when the category id is in `lfg_active_categories`, false otherwise.

use crate::c_api::ensure_namespace;
use crate::lua_bridge::table_set_rust_fn_static;
use rilua::LuaResult;
use rilua::vm::gc::arena::GcRef;
use rilua::vm::state::LuaState;
use rilua::vm::table::Table;
#[cfg(group_finder_api)]
pub use sim_base::c_api::c_lfg_info::BackfillDungeonRow;
#[cfg(group_finder_api)]
pub use sim_base::c_api::c_lfg_info::LfgPartyObservations;
pub use sim_base::c_api::c_lfg_info::PremadeGroupFinderStyle;
pub use sim_social::c_api::c_lfg_info::admin_set_can_use_premade_group;
pub(crate) use sim_social::c_api::c_lfg_info::admin_set_premade_group_finder_style;
use sim_social::c_api::c_lfg_info::confirm_expand_search;
#[cfg(classic_client_api)]
use sim_social::c_api::c_lfg_info::level_up_instances;
use sim_social::c_api::c_lfg_info::register_access_methods;
#[cfg(modern_retail_api)]
use sim_social::c_api::c_lfg_info::register_active_dungeon_name;
#[cfg(not(modern_retail_api))]
use sim_social::c_api::c_lfg_info::register_active_dungeon_name;
use sim_social::c_api::c_lfg_info::register_category_methods;
use sim_social::c_api::c_lfg_info::register_dungeon_methods;
#[cfg(feature = "client-wowforever")]
pub(crate) use sim_social::c_api::c_lfg_info::register_forever_admin;
use sim_social::c_api::c_lfg_info::register_queue_state_methods;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
use sim_social::c_api::c_lfg_info::set_finder_access;
use sim_social::c_api::c_lfg_info::set_lfg_queue_data;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
use sim_social::c_api::c_lfg_info::show_expand_search_prompt;
#[cfg(group_finder_api)]
use sim_social::c_api::c_lfg_info::supply_party_slot;

#[cfg(modern_retail_api)]
mod cross_faction_queue;

pub(crate) fn register_c_lfg_info_surface(state: &mut LuaState) -> LuaResult<()> {
    let table_ref = ensure_namespace(state, "C_LFGInfo")?;
    register_access_methods(state, table_ref)?;
    register_category_methods(state, table_ref)?;
    register_dungeon_methods(state, table_ref)?;
    if crate::client_profile::ACTIVE != crate::client_profile::ClientProfile::Wrath {
        register_queue_state_methods(state, table_ref)?;
    }
    if crate::client_profile::ACTIVE.shares_retail_12_api() {
        // LFGInfoDocumentation.lua:85-91 is byte-identical on Retail and Forever.
        table_set_rust_fn_static(
            state,
            table_ref,
            "ConfirmLfgExpandSearch",
            confirm_expand_search,
        )?;
    }
    #[cfg(classic_client_api)]
    table_set_rust_fn_static(state, table_ref, "GetLevelUpInstances", level_up_instances)?;
    register_service_availability(state, table_ref)?;
    register_active_dungeon_name(state, table_ref)
}

fn register_service_availability(state: &mut LuaState, table: GcRef<Table>) -> LuaResult<()> {
    use crate::client_profile::{ACTIVE, ClientProfile};
    if ACTIVE != ClientProfile::Wrath {
        super::lfr_availability::register(state, table)?;
    }
    if matches!(
        ACTIVE,
        ClientProfile::Retail
            | ClientProfile::Ptr
            | ClientProfile::Mists
            | ClientProfile::WowForever
    ) {
        super::scenario_finder_availability::register(state, table)?;
    }
    #[cfg(modern_retail_api)]
    cross_faction_queue::register(state, table)?;
    Ok(())
}

/// Supplies queue entries and lock rows on every client.
pub(crate) fn register_admin(
    builder: crate::lua_bridge::TableBuilder,
) -> LuaResult<crate::lua_bridge::TableBuilder> {
    let builder = builder.set_function("SetLfgQueueData", set_lfg_queue_data)?;
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    let builder = builder
        .set_function("ShowLfgExpandSearchPrompt", show_expand_search_prompt)?
        .set_function("SetLfrAvailability", super::lfr_availability::supply)?
        .set_function("SetFinderAccess", set_finder_access)?;
    #[cfg(group_finder_api)]
    let builder = builder.set_function("SetLfgPartySlot", supply_party_slot)?;
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    let builder = builder.set_function(
        "SetScenarioFinderAvailability",
        super::scenario_finder_availability::supply,
    )?;
    Ok(builder)
}
