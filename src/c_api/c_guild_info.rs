//! Local-player tabard DTOs from existing guild-logo colors and supplied numeric metadata.
//!
//! Filename-to-fileID/style conversion is not inferred. Until the host supplies
//! both numeric fields, the documented optional query result is unavailable.

pub use sim_base::c_api::c_guild_info::GuildRecipeQuery;
pub use sim_base::c_api::c_guild_info::GuildRenameStatus;
pub use sim_base::c_api::c_guild_info::GuildRequest;
pub use sim_base::c_api::c_guild_info::GuildRequestInputs;
pub use sim_base::c_api::c_guild_info::GuildTabardMetadata;
pub(crate) use sim_social::c_api::c_guild_info::admin_set_encounter_news_enabled;
#[cfg(community_api)]
pub(crate) use sim_social::c_api::c_guild_info::admin_set_guild_events_enabled;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub(crate) use sim_social::c_api::c_guild_info::admin_set_guild_preferred_play_settings_features;
#[cfg(community_api)]
pub(crate) use sim_social::c_api::c_guild_info::admin_set_guild_rename_status;
#[cfg(community_api)]
pub(crate) use sim_social::c_api::c_guild_info::admin_set_guild_reputation_enabled;
pub(crate) use sim_social::c_api::c_guild_info::admin_set_tabard_metadata;
#[cfg(community_api)]
use sim_social::c_api::c_guild_info::get_guild_rank_order;
use sim_social::c_api::c_guild_info::get_guild_tabard_info;
use sim_social::c_api::c_guild_info::get_preferred_play_settings_features;
use sim_social::c_api::c_guild_info::register_capability_queries;
use sim_social::c_api::c_guild_info::register_membership_query;
use sim_social::c_api::c_guild_info::register_news_filters;
#[cfg(modern_retail_api)]
use sim_social::c_api::c_guild_info::register_preferred_play_methods;
use sim_social::c_api::c_guild_info::register_rename_methods;
use sim_social::c_api::c_guild_info::register_retail_1215_methods;
#[cfg(modern_retail_api)]
pub(crate) mod preferred_play;

#[cfg(community_api)]
mod rename;
#[cfg(community_api)]
pub(crate) use rename::admin_set_rename_required;

use crate::c_api::ensure_namespace;
use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_bridge::table_set_rust_fn_static;
use rilua::LuaResult;
use rilua::vm::state::LuaState;

mod recipes;
#[cfg(classic_client_api)]
mod roster_commands;

pub(crate) fn register(state: &mut LuaState) -> LuaResult<()> {
    if ACTIVE == ClientProfile::Wrath {
        return Ok(());
    }
    let namespace = ensure_namespace(state, "C_GuildInfo")?;
    table_set_rust_fn_static(
        state,
        namespace,
        "GetGuildTabardInfo",
        get_guild_tabard_info,
    )?;
    register_capability_queries(state, namespace)?;
    register_rename_methods(state, namespace)?;
    register_news_filters(state, namespace)?;
    register_membership_query(state, namespace)?;
    recipes::register(state)?;
    if ACTIVE.shares_retail_12_api() {
        table_set_rust_fn_static(
            state,
            namespace,
            "GetPreferredPlaySettingsFeatures",
            get_preferred_play_settings_features,
        )?;
    }
    #[cfg(community_api)]
    table_set_rust_fn_static(state, namespace, "GetGuildRankOrder", get_guild_rank_order)?;
    #[cfg(modern_retail_api)]
    register_preferred_play_methods(state, namespace)?;
    let retail_1215 = ACTIVE.uses_retail_model() && cfg!(feature = "retail-12-1-5");
    if retail_1215 || ACTIVE == ClientProfile::WowForever {
        register_retail_1215_methods(state, namespace)?;
    }
    #[cfg(classic_client_api)]
    roster_commands::register(state, namespace)?;
    Ok(())
}
