//! The steps between the letters of a text, the one place that shapes text for
//! measuring, drawing and the caret (docs/specs/fontstring-letter-steps.md).

#[cfg(test)]
use crate::font::LineRule;
#[cfg(test)]
use crate::font::WowFontSystem;
#[cfg(test)]
use crate::render::inline_markup::WindowShape;
#[cfg(test)]
use crate::widget::TextOutline;
#[cfg(test)]
use cosmic_text::Wrap;
pub(crate) use sim_base::render::letter_steps::ShapeLimits;
pub use sim_base::render::letter_steps::TextFace;
pub(crate) use sim_base::render::letter_steps::line_width;
pub use sim_base::render::letter_steps::shadow_room;

#[cfg(test)]
#[path = "letter_steps_tests.rs"]
mod tests;
