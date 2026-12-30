//! WoW UI Simulator
//!
//! A standalone environment for testing World of Warcraft addons outside the game.
//! Embeds Lua 5.1 and implements the WoW widget API.

pub use sim_gui::iced_app;
pub use wow_ui_sim_core::*;

#[cfg(feature = "gui")]
pub use sim_gui::{dump_texture, render};

#[cfg(feature = "gui")]
pub mod screenshot_output {
    pub use sim_gui::screenshot_output::save_screenshot;
    pub use wow_ui_sim_core::screenshot_output::*;
}

#[cfg(feature = "gui")]
pub use sim_gui::iced_app::{DebugOptions, run_iced_ui};
