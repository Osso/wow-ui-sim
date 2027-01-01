//! The text a FontString draws, with "..." where it does not fit
//! (clean-room answers 205 and 206). Text sizes are in FontString units.

use crate::font::TextFace;
use crate::font::WowFontSystem;
use crate::render::indented_wrap::SIZE_TOLERANCE;
use crate::render::indented_wrap::Wrap;
use crate::widget::Frame;
pub use sim_base::render::single_line::Line;
pub(crate) use sim_base::render::single_line::cut_copy;
use sim_base::render::single_line::draws_one_line;
pub use sim_base::render::single_line::leaves_limits;
use sim_base::render::single_line::markup_extent;
use sim_base::render::single_line::measured_line;
pub use sim_base::render::single_line::non_space_wraps;
pub use sim_base::render::single_line::permitted_lines;
pub use sim_base::render::single_line::widest_line_width;

/// The explicit or anchored height of `frame`, whose rectangle is `rect_height`
/// high on screen; none when only the text sets it.
pub fn bounding_height(frame: &Frame, rect_height: f32) -> Option<f32> {
    let height = rect_height / frame.effective_scale.max(1e-6);
    let from_text = frame.height_is_text_auto && (height - frame.height).abs() <= SIZE_TOLERANCE;
    (!from_text).then_some(height)
}

/// The lines that are laid out: one with word wrap off, else those of
/// [`permitted_lines`], and with `maxLines` only those that start inside
/// `height`. Such a line is complete.
/// Dots and `IsTruncated()` do not see this second limit (answer 214).
pub fn laid_out_lines(frame: &Frame, height: Option<f32>, ppu: f32) -> u32 {
    if draws_one_line(frame) {
        return 1;
    }
    let limit = permitted_lines(frame, height, ppu);
    let height = height.filter(|height| *height > 0.0 && frame.max_lines > 0);
    let started = height.and_then(|height| started_lines(frame, height, ppu));
    started.map_or(limit, |started| limit.min(started))
}

/// Line n starts inside `height` when n - 1 line heights and spacings are lower
/// than it.
fn started_lines(frame: &Frame, height: f32, ppu: f32) -> Option<u32> {
    let text_scale = (frame.text_scale as f32).max(f32::MIN_POSITIVE);
    let line = measured_line(frame, ppu)?;
    let lines = (height / text_scale - SIZE_TOLERANCE) / (line.height + line.spacing);
    Some((lines.ceil() as u32).max(1))
}

/// The widest line, measured as `GetWrappedWidth` does, and the line count of
/// `text`, or of `markup` when the text holds icons, broken at `width`: by
/// `WordOrGlyph` where drawing wraps it, by `Glyph` between any letters. Nothing
/// without a text or a width.
pub(crate) fn fitted_extent(
    fonts: &mut WowFontSystem,
    (text, markup): (&str, Option<&str>),
    face: &TextFace<'_>,
    (width, breaks): (f32, cosmic_text::Wrap),
) -> (f32, usize) {
    match markup {
        Some(markup) => {
            let wrap = (Wrap::from(Some(width)), breaks);
            markup_extent(fonts, markup, face, wrap, |line| line.measured)
        }
        None if text.is_empty() || width <= 0.0 => (0.0, 0),
        None if breaks == cosmic_text::Wrap::Glyph => fonts.letter_extent(text, face, width),
        None => fonts.measured_extent(text, face, width),
    }
}
