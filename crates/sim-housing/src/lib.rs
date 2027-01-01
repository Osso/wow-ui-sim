//! WoW UI Simulator
//!
//! A standalone environment for testing World of Warcraft addons outside the game.
//! Embeds Lua 5.1 and implements the WoW widget API.

#[cfg(test)]
include!("../../../tests/common/profile_fixtures.rs");
pub mod atlas;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub(crate) use sim_data_profile::atlas_elements;
pub mod c_api;
pub mod client_profile;
pub mod event;
#[cfg(modern_retail_api)]
pub use sim_data_profile::global_strings;
pub mod items;
pub mod lua_api;
pub use sim_lua_bridge as lua_bridge;
pub mod seen_choices;
pub mod spell_lookup;
