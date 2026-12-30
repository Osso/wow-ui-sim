//! Iced GUI front end and simulator binaries for `wow-ui-sim`.

#[cfg(feature = "fast-build")]
use iced_dynamic as _;

#[cfg(feature = "gui")]
pub mod dump_texture;
pub mod iced_app;
#[cfg(feature = "gui")]
pub mod render;
#[cfg(feature = "gui")]
pub mod screenshot_output;
