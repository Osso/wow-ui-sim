//! Indented word wrap: every drawn line after the first of one layout starts
//! 15 screen pixels in and wraps that much narrower. Measuring and drawing
//! both take their lines from here (docs/specs/fontstring-spacing.md).

#[cfg(feature = "gui")]
use crate::widget::TextJustify;
use cosmic_text::{Attrs, Buffer, FontSystem, LayoutRun, Shaping};

const INDENT_SCREEN_PIXELS: f32 = 15.0;

/// Two text sizes are the same within this difference: a width comes back from
/// a scale or an anchor with a rounding error.
pub(crate) const SIZE_TOLERANCE: f32 = 0.01;

/// The width that a line of text in bounds `width` wide may take before it
/// wraps. Measuring and drawing both wrap here.
pub(crate) fn wrap_limit(width: f32) -> f32 {
    width + SIZE_TOLERANCE
}

/// The indent in layout units of `pixels_per_unit` screen pixels each.
pub fn indent_in_units(indented: bool, pixels_per_unit: f32) -> f32 {
    if indented && pixels_per_unit > 0.0 {
        INDENT_SCREEN_PIXELS / pixels_per_unit
    } else {
        0.0
    }
}

/// Where a line of `line_width` starts in bounds `width` wide: the point of the
/// bounds its text is justified to, from their left, and the offset of the line
/// from that point. `indent` is zero for the first line.
#[cfg(feature = "gui")]
pub(crate) fn line_x(justify: TextJustify, width: f32, line_width: f32, indent: f32) -> (f32, f32) {
    match justify {
        TextJustify::Left => (0.0, indent),
        TextJustify::Center => (width / 2.0, -line_width / 2.0),
        TextJustify::Right => (width, -line_width - indent),
    }
}

/// Where measured text wraps and its indent, in layout units, and the line
/// limit of its height.
#[derive(Clone, Copy)]
pub struct Wrap {
    pub width: Option<f32>,
    pub indent: f32,
    /// Lines that count for the height; 0 is no limit.
    pub max_lines: u32,
}

impl From<Option<f32>> for Wrap {
    fn from(width: Option<f32>) -> Self {
        Self {
            width,
            indent: 0.0,
            max_lines: 0,
        }
    }
}

/// How many of `lines` wrapped lines are drawn under the `max_lines` limit,
/// where 0 is no limit. Drawing, measurement and truncation use this.
pub(crate) fn drawn_line_count(lines: usize, max_lines: u32) -> usize {
    match max_lines {
        0 => lines,
        limit => lines.min(limit as usize),
    }
}

/// The text after the first drawn line, shaped again at the narrower width.
pub(crate) struct IndentedTail {
    pub(crate) buffer: Buffer,
    indent: f32,
}

/// The tail of `head`, which holds `text` shaped at the full width. `None`
/// without an indent or a second line.
pub(crate) fn shape_tail(
    fonts: &mut FontSystem,
    head: &Buffer,
    text: &str,
    attrs: &Attrs<'_>,
    indent: f32,
) -> Option<IndentedTail> {
    if indent <= 0.0 {
        return None;
    }
    let start = second_line_start(head)?;
    let (width, height) = head.size();
    let metrics = head.metrics();
    let width = width.map(|width| (width - indent).max(1.0));
    let height = height.map(|height| (height - metrics.line_height).max(0.0));
    let mut buffer = Buffer::new(fonts, metrics);
    buffer.set_size(fonts, width, height);
    buffer.set_text(fonts, &text[start..], attrs, Shaping::Advanced, None);
    buffer.shape_until_scroll(fonts, true);
    Some(IndentedTail { buffer, indent })
}

/// Byte offset in the whole text where the second drawn line of `head` begins.
pub(crate) fn second_line_start(head: &Buffer) -> Option<usize> {
    let mut runs = head.layout_runs();
    let first = runs.next()?.line_i;
    let second = runs.next()?;
    let line_start: usize = head.lines[..second.line_i]
        .iter()
        .map(|line| line.text().len() + line.ending().as_str().len())
        .sum();
    if second.line_i != first {
        return Some(line_start);
    }
    let wrapped_at = second.glyphs.iter().map(|glyph| glyph.start).min();
    Some(line_start + wrapped_at.unwrap_or(second.text.len()))
}

/// One drawn line: its run, its baseline from the top of the whole layout and
/// its indent, zero for the first line and for text without the indent.
pub(crate) type PlacedRun<'a> = (LayoutRun<'a>, f32, f32);

/// The drawn lines of one layout: all of `head`, or its first line and the
/// lines of `tail`.
pub(crate) fn placed_runs<'a>(
    head: &'a Buffer,
    tail: Option<&'a IndentedTail>,
) -> Vec<PlacedRun<'a>> {
    let head_lines = if tail.is_some() { 1 } else { usize::MAX };
    let line_height = head.metrics().line_height;
    let first = head.layout_runs().take(head_lines).map(|run| {
        let line_y = run.line_y;
        (run, line_y, 0.0)
    });
    let rest = tail.into_iter().flat_map(move |tail| {
        tail.buffer.layout_runs().map(move |run| {
            let line_y = run.line_y + line_height;
            (run, line_y, tail.indent)
        })
    });
    first.chain(rest).collect()
}
