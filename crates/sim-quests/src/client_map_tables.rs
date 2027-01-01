#[cfg(client_ui_map_table)]
#[cfg(classic_client_api)]
pub(crate) use sim_base::client_map_tables::UI_MAP;
pub(crate) use sim_base::client_map_tables::ZONE_POSITION_AREAS;
pub(crate) use sim_base::client_map_tables::ZONE_POSITION_RUNS;
#[cfg(client_ui_map_table)]
pub(crate) use sim_base::client_map_tables::map_systems;
#[cfg(not(client_ui_map_table))]
pub(crate) use sim_base::client_map_tables::map_systems;
pub(crate) use sim_base::client_map_tables::number;
pub(crate) use sim_base::client_map_tables::rows;
