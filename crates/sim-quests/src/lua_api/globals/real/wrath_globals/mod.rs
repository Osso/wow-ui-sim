use sim_base::lua_api::globals::real::wrath_globals::Aliases;
pub(super) use sim_base::lua_api::globals::real::wrath_globals::flag;
pub mod quest_actions;
pub mod quest_log;
pub mod quest_rewards;
pub mod social_quest;
pub mod world_trade;
#[cfg(not(client_map_tables))]
pub(crate) use world_trade::player_ui_map;
