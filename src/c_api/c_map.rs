pub use sim_base::c_api::c_map::UnitMapPosition;
#[cfg(not(feature = "client-wrath"))]
pub(crate) use sim_quests::c_api::c_map::register_admin;
pub(crate) use sim_quests::c_api::c_map::register_c_map_surface;
pub use sim_quests::c_api::c_map::unit_pins::{UnitPin, unit_pins};
#[cfg(classic_client_api)]
mod arrival;
#[cfg(not(feature = "client-wrath"))]
mod levels;
#[cfg(client_map_tables)]
mod player_position;
#[cfg(client_map_tables)]
pub use player_position::PlayerWorldPosition;
mod user_waypoint;
#[cfg(classic_client_api)]
pub use arrival::WorldPlace;
