//! Rendering module for WoW UI frames.
//!
//! Text measurement and layout. The GPU renderer is in `sim-gui`.

pub(crate) mod editbox_layout;
pub use editbox_layout::editbox_selection_rects;
pub mod indented_wrap;
pub mod inline_layout;
pub(crate) mod known_faces;
pub(crate) mod known_shapes;
pub(crate) mod letter_steps;
pub mod single_line;

pub mod font {
    pub use crate::font::*;
}

pub use crate::BlendMode;
pub use crate::font::WowFontSystem;

pub use sim_render::inline_markup;
pub use sim_render::wow_markup;
pub use sim_render::wow_markup::strip_markup_with_colors;
pub use sim_render::{PluralWords, choose_plural_words, with_plural_words};
pub use sim_render::{display_parts, strip_clipboard_markup, strip_display_markup};
pub use sim_render::{letter_count, strip_wow_markup};

#[cfg(test)]
mod tests {
    use super::strip_wow_markup;

    #[test]
    fn strips_spell_link_before_wow_newline_escape() {
        assert_eq!(
            strip_wow_markup("|cFF2959D3|Hspell:1225135|h[Suppression Zones]|h|r|nNext"),
            "[Suppression Zones]\nNext"
        );
    }
}
