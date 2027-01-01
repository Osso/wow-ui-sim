pub mod world_map;
#[cfg(not(client_map_tables))]
pub(crate) use world_map::player_ui_map;
