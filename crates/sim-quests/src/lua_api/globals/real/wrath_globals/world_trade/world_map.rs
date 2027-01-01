#[cfg(not(client_map_tables))]
pub(crate) use sim_base::lua_api::globals::real::wrath_globals::world_trade::world_map::player_ui_map;
use sim_base::lua_api::globals::real::wrath_globals::world_trade::world_map::push_numbers;
use sim_base::lua_api::globals::real::wrath_globals::world_trade::world_map::selected_map;
use sim_base::lua_api::globals::real::wrath_globals::world_trade::world_map::shown_map;
pub mod quests;
