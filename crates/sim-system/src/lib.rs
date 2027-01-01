//! WoW UI Simulator
//!
//! A standalone environment for testing World of Warcraft addons outside the game.
//! Embeds Lua 5.1 and implements the WoW widget API.

#[cfg(test)]
include!("../../../tests/common/profile_fixtures.rs");
pub mod app_icon_render;
pub mod blizzard_ui_sync;
pub mod c_api;
pub mod client_profile;
pub mod config;
pub mod cvars;
pub mod error;
pub mod event;
pub mod extract_textures;
pub mod forever_db2;
pub mod forever_spell_data;
pub use sim_data_profile::global_strings;
pub mod install_paths;
pub mod key_names;
pub mod keybinding_cache;
pub mod layout;
pub mod limited_listfile;
pub mod loader;
pub use sim_texture::logging;
pub mod lua_api;
pub use sim_lua_bridge as lua_bridge;
pub mod lua_errors;
pub mod paths;
pub mod render;
pub mod saved_variables;
pub mod screen;
pub mod server_time;
pub mod sound;
#[cfg(not(feature = "client-wowforever"))]
#[cfg(feature = "client-ptr")]
pub use sim_data::specializations;
pub mod spell_description_resolver;
pub mod spell_lookup;
pub mod spell_power;
pub mod stack;
pub mod texture;
pub mod toc;
pub mod widget;
pub mod xml;

pub use error::{Error, Result};

pub use sim_widget::LayoutRect;
