//! Rendering module for WoW UI frames.
//!
//! Text measurement and layout. The GPU renderer is in `sim-gui`.

pub mod editbox_layout;
pub mod indented_wrap;
pub mod inline_layout;
pub(crate) mod known_faces;
pub(crate) mod known_shapes;
pub mod letter_steps;
pub mod single_line;

pub mod font {
    pub use crate::font::*;
}

pub use sim_render::choose_plural_words;
pub use sim_render::display_parts;
pub use sim_render::inline_markup;
pub use sim_render::strip_wow_markup;
pub use sim_render::with_plural_words;
pub use sim_render::wow_markup;
