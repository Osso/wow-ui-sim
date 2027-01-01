//! Rendering module for WoW UI frames.
//!
//! Text measurement and layout. The GPU renderer is in `sim-gui`.

pub mod editbox_layout;
pub mod indented_wrap;
pub mod letter_steps;
pub mod single_line;

pub mod font {
    pub use crate::font::*;
}

pub use crate::BlendMode;

pub use sim_render::inline_markup;
pub use sim_render::strip_display_markup;
pub use sim_render::{PluralWords, choose_plural_words, with_plural_words};
pub use sim_render::{letter_count, strip_wow_markup};
