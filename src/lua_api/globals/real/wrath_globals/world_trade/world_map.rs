//! Wrath world map: the shown map, zoom, zone clicks and the player's position.
//!
//! Consumers: Wrath `WorldMapFrame.lua`, `WatchFrame.lua`.
//! `C_Map` on Wrath holds Retail seed data only, so the zone list is in `zones`.
//! Geometry comes from the Retail `UiMapAssignment` rows (INFERRED equal for these zones).
//! The shown map is `wrath_legacy.selected_map`: continent -1 is the cosmic map,
//! 0 the world map, and zone 0 a continent map.

pub(super) use sim_system::lua_api::globals::real::wrath_globals::world_trade::world_map::get_corpse_map_position;
pub(super) use sim_system::lua_api::globals::real::wrath_globals::world_trade::world_map::get_current_map_area_id;
pub(super) use sim_system::lua_api::globals::real::wrath_globals::world_trade::world_map::get_death_release_position;
pub(super) use sim_system::lua_api::globals::real::wrath_globals::world_trade::world_map::get_map_continents;
pub(super) use sim_system::lua_api::globals::real::wrath_globals::world_trade::world_map::get_map_info;
pub(super) use sim_system::lua_api::globals::real::wrath_globals::world_trade::world_map::get_map_zones;
pub(super) use sim_system::lua_api::globals::real::wrath_globals::world_trade::world_map::get_player_map_position;
pub(super) use sim_system::lua_api::globals::real::wrath_globals::world_trade::world_map::is_zoom_out_available;
pub(super) use sim_system::lua_api::globals::real::wrath_globals::world_trade::world_map::process_map_click;
pub(super) use sim_system::lua_api::globals::real::wrath_globals::world_trade::world_map::set_map_by_id;
pub(super) use sim_system::lua_api::globals::real::wrath_globals::world_trade::world_map::set_map_to_current_zone;
pub(super) use sim_system::lua_api::globals::real::wrath_globals::world_trade::world_map::set_map_zoom;
pub(super) use sim_system::lua_api::globals::real::wrath_globals::world_trade::world_map::update_map_highlight;
pub(super) use sim_system::lua_api::globals::real::wrath_globals::world_trade::world_map::zoom_out;
pub(super) mod floors;
pub(super) mod overlays;
pub(super) mod quests;
