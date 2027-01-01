//! WoW UI Simulator
//!
//! A standalone environment for testing World of Warcraft addons outside the game.
//! Embeds Lua 5.1 and implements the WoW widget API.

#[cfg(test)]
include!("../../../tests/common/profile_fixtures.rs");

pub mod addon_enable_state;
pub mod addon_tests;
pub mod asset_resolver_config;
pub mod blizzard_ui_sync;
pub mod c_api;
pub mod client_profile;
pub mod cvars;
pub mod debug_helpers;
pub mod dump;
pub mod error;
#[cfg(not(target_os = "linux"))]
pub mod inspector_server_stub;
pub mod items;
pub mod layout;
pub mod limited_listfile;
pub mod loader;
pub use sim_texture::logging;
pub mod lua_api;
pub use sim_lua_bridge as lua_bridge;
pub mod lua_errors;
#[cfg(unix)]
pub mod lua_server;
#[cfg(not(unix))]
#[path = "lua_server_windows.rs"]
pub mod lua_server;
pub mod paths;
#[cfg(feature = "retail-12-1-0")]
pub mod ptr;
pub mod screen;
pub mod screenshot_output;
pub mod self_test;
pub mod server_snapshot_import;
pub mod startup;
pub mod texture;
pub mod toc;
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

pub use sim_widget::LayoutRect;
