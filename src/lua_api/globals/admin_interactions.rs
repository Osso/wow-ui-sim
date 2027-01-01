pub(super) use sim_combat::lua_api::globals::admin_interactions::close_mailbox;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub(super) use sim_combat::lua_api::globals::admin_interactions::open_chromie_time;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub(super) use sim_combat::lua_api::globals::admin_interactions::open_contribution_collector;
pub(super) use sim_combat::lua_api::globals::admin_interactions::open_guild_bank;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub(super) use sim_combat::lua_api::globals::admin_interactions::open_guild_rename;
pub(super) use sim_combat::lua_api::globals::admin_interactions::open_item_upgrade;
pub(super) use sim_combat::lua_api::globals::admin_interactions::open_mailbox;
pub(super) use sim_combat::lua_api::globals::admin_interactions::open_petition_vendor;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub(super) use sim_combat::lua_api::globals::admin_interactions::open_world_map_interaction;
pub(super) use sim_combat::lua_api::globals::admin_interactions::set_interaction_npc;
