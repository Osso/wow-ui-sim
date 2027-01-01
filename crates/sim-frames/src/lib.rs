//! WoW UI Simulator
//!
//! A standalone environment for testing World of Warcraft addons outside the game.
//! Embeds Lua 5.1 and implements the WoW widget API.

#[cfg(test)]
include!("../../../tests/common/profile_fixtures.rs");
pub mod asset_resolver_config;
pub mod atlas;
pub(crate) use sim_data_profile::atlas_data;
pub(crate) use sim_data_profile::atlas_elements;
pub mod c_api;
pub mod client_profile;
pub mod error;
pub mod event;
#[path = "render/font.rs"]
pub mod font;
pub mod layout;
pub mod limited_listfile;
pub mod loader;
pub mod lua_api;
pub use sim_data::manifest_interface_data;
pub use sim_lua_bridge as lua_bridge;
pub mod quest_poi_blobs;
pub mod render;
pub mod screen;
pub mod spell_lookup;
pub mod spells;
pub mod texture;
pub mod tooltip_measure;
#[cfg(feature = "client-wowforever")]
#[cfg(all(feature = "casc", test))]
pub use c_api::forever_talents::catalog as traits;
#[cfg(not(feature = "client-wowforever"))]
#[cfg(all(feature = "casc", test))]
pub use sim_data::traits;
pub mod widget;
#[cfg(any(
    feature = "client-wrath",
    feature = "client-mists",
    feature = "client-era",
    feature = "client-anniversary"
))]
pub mod wrath;
pub mod xml;

pub use error::{Error, Result};

pub use sim_widget::{BlendMode, LayoutRect};
