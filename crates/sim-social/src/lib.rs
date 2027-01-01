//! WoW UI Simulator
//!
//! A standalone environment for testing World of Warcraft addons outside the game.
//! Embeds Lua 5.1 and implements the WoW widget API.

#[cfg(test)]
include!("../../../tests/common/profile_fixtures.rs");
pub mod c_api;
pub mod client_profile;
pub mod error;
pub mod event;
pub mod lua_api;
pub use sim_lua_bridge as lua_bridge;
pub mod screen;
pub mod server_time;
pub mod spell_lookup;
pub mod widget;

pub use error::Result;
