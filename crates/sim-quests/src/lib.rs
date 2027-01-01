//! WoW UI Simulator
//!
//! A standalone environment for testing World of Warcraft addons outside the game.
//! Embeds Lua 5.1 and implements the WoW widget API.

#[cfg(test)]
include!("../../../tests/common/profile_fixtures.rs");
pub mod areas;
pub mod c_api;
pub mod client_profile;
pub mod dungeon_score_rarity_data;
pub mod dungeon_score_rarity_pin;
pub mod dungeon_score_rarity_runtime;
pub use sim_data::encounter_journal_data;
pub mod error;
pub mod event;
pub use sim_data_profile::global_strings;
pub mod items;
pub mod lua_api;
pub use sim_data::manifest_interface_data;
pub use sim_lua_bridge as lua_bridge;
#[cfg(not(feature = "client-wrath"))]
pub mod client_map_tables;
pub mod map_art;
pub mod map_exploration;
pub mod quest_poi_blobs;
pub mod server_time;
pub mod spell_lookup;
#[cfg(feature = "client-wowforever")]
pub use c_api::forever_talents::catalog as traits;
#[cfg(not(feature = "client-wowforever"))]
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub use sim_data::traits;
pub use sim_data::ui_maps;
pub mod widget;

pub use error::{Error, Result};
