//! Line breaking of text with inline texture and atlas escapes. Measurement,
//! drawing and hit tests lay out by these functions, so they break lines at the
//! same places.

use crate::render::font::{WowFontSystem, line_height_for_font_size};
use crate::render::indented_wrap::drawn_line_count;
use crate::render::inline_markup::{InlineIcon, InlinePiece, split_inline_markup_with_colors};
use sim_render::wow_markup::{InlineColorChange, QualityOverrides};

/// Text in one color, escapes included.
pub struct InlineTextRun<'a> {
    pub text: &'a str,
    pub color: [f32; 4],
}

/// The inputs that decide where the lines of runs break.
pub(crate) struct InlineLayoutSpec<'a> {
    pub(crate) runs: &'a [InlineTextRun<'a>],
    pub(crate) font_path: Option<&'a str>,
    pub(crate) font_size: f32,
    /// Units of `font_size` per UI unit, for the icon sizes of the escapes.
    pub(crate) icon_scale: f32,
    /// Width that word wrap breaks at, in the units of `font_size`.
    pub(crate) wrap_width: f32,
    pub(crate) word_wrap: bool,
    pub(crate) max_lines: u32,
    pub(crate) smooth_scaling: bool,
    /// Indented-wrap offset in the units of `font_size`, or zero.
    pub(crate) indent: f32,
}

impl InlineLayoutSpec<'_> {
    /// The offset of line `index`; the first line has none.
    pub(crate) fn line_indent(&self, index: usize) -> f32 {
        if index == 0 { 0.0 } else { self.indent }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) enum InlineItem {
    Text(InlineText),
    Icon(InlineIcon),
}

/// Escape-free text of a line: the color of its run, and the `|c`/`|r`
/// changes inside it, counted in characters from its start.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct InlineText {
    pub(crate) text: String,
    pub(crate) color: [f32; 4],
    pub(crate) colors: Vec<InlineColorChange>,
    /// Its first character in the visible text of all runs.
    pub(crate) position: usize,
}

/// A laid-out item: its x within the line and its size in screen pixels.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct PlacedItem {
    pub(crate) item: InlineItem,
    pub(crate) x: f32,
    pub(crate) width: f32,
    pub(crate) height: f32,
}

#[derive(Debug, Default, Clone, PartialEq)]
pub(crate) struct InlineLine {
    pub(crate) items: Vec<PlacedItem>,
    pub(crate) width: f32,
}

/// The laid-out lines of runs and their heights.
pub(crate) struct InlineBlock {
    pub(crate) lines: Vec<InlineLine>,
    pub(crate) heights: Vec<f32>,
    /// Height of a line of text, without icons.
    #[cfg(feature = "gui")]
    pub(crate) line_height: f32,
}

impl InlineBlock {
    pub(crate) fn total_height(&self, spacing: f32) -> f32 {
        self.heights.iter().sum::<f32>() + self.lines.len().saturating_sub(1) as f32 * spacing
    }
}

pub(crate) fn lay_out_block(
    font_system: &mut WowFontSystem,
    overrides: &QualityOverrides,
    spec: &InlineLayoutSpec<'_>,
) -> Option<InlineBlock> {
    let line_height = line_height_for_font_size(spec.font_size, spec.smooth_scaling)?;
    let mut lines = layout_inline_runs(spec, overrides, |text| {
        font_system.measure_text_advance(text, spec.font_path, spec.font_size)
    });
    lines.truncate(drawn_line_count(lines.len(), spec.max_lines));
    let heights = line_box_heights(&lines, line_height);
    Some(InlineBlock {
        lines,
        heights,
        #[cfg(feature = "gui")]
        line_height,
    })
}

/// Height of each laid-out line: the text's line height, or its tallest
/// icon when that is taller. R88e.6 verifies this height increase. The
/// centering here is simulator policy; the native default vertical mode is UNKNOWN.
pub(crate) fn line_box_heights(lines: &[InlineLine], line_height: f32) -> Vec<f32> {
    lines
        .iter()
        .map(|line| {
            line.items
                .iter()
                .filter(|placed| matches!(placed.item, InlineItem::Icon(_)))
                .fold(line_height, |height, placed| height.max(placed.height))
        })
        .collect()
}

/// Break the runs into lines. A line ends at a line break and, with word
/// wrap, before a word or icon that would cross the right edge of the
/// bounds. R88e.6 verifies that accepted icon width enters the wrap check.
/// `measure` gives the pixel width of escape-free text.
pub(crate) fn layout_inline_runs(
    spec: &InlineLayoutSpec<'_>,
    overrides: &QualityOverrides,
    mut measure: impl FnMut(&str) -> f32,
) -> Vec<InlineLine> {
    let mut lines = vec![InlineLine::default()];
    let mut run_start = 0;
    for run in spec.runs {
        let (pieces, colors) = split_inline_markup_with_colors(run.text, overrides);
        let mut position = 0;
        for piece in pieces {
            match piece {
                InlinePiece::Text(text) => {
                    let piece = RunPiece {
                        text: &text,
                        position,
                        run_start,
                        color: run.color,
                        colors: &colors,
                    };
                    place_text(&mut lines, spec, piece, &mut measure);
                    position += text.chars().count();
                }
                InlinePiece::Icon(icon) => place_icon(&mut lines, spec, icon),
            }
        }
        run_start += position;
    }
    lines
}

/// A text piece of a run: `position` is its first character in the run's
/// visible text, which the run's color changes count in.
struct RunPiece<'a> {
    text: &'a str,
    position: usize,
    /// Visible characters of the runs before this one.
    run_start: usize,
    color: [f32; 4],
    colors: &'a [InlineColorChange],
}

fn place_text(
    lines: &mut Vec<InlineLine>,
    spec: &InlineLayoutSpec<'_>,
    piece: RunPiece<'_>,
    measure: &mut impl FnMut(&str) -> f32,
) {
    let mut position = piece.position;
    for (index, paragraph) in piece.text.split('\n').enumerate() {
        if index > 0 {
            lines.push(InlineLine::default());
            position += 1;
        }
        for chunk in text_chunks(paragraph, spec.word_wrap) {
            let length = chunk.chars().count();
            let item = InlineItem::Text(InlineText {
                text: chunk.to_string(),
                color: piece.color,
                colors: span_colors(piece.colors, position, length),
                position: piece.run_start + position,
            });
            let breakable = !chunk.trim().is_empty();
            let width = measure(chunk);
            place(lines, spec, breakable, item, width, 0.0);
            position += length;
        }
    }
}

/// The changes that paint `length` characters from `start`, counted from
/// `start`. A color already in force there opens the list.
fn span_colors(
    changes: &[InlineColorChange],
    start: usize,
    length: usize,
) -> Vec<InlineColorChange> {
    let first = changes.partition_point(|change| change.scalar_position <= start);
    let carried = changes[..first].last().map(|change| InlineColorChange {
        scalar_position: 0,
        rgba: change.rgba,
    });
    let within = changes[first..]
        .iter()
        .take_while(|change| change.scalar_position < start + length)
        .map(|change| InlineColorChange {
            scalar_position: change.scalar_position - start,
            rgba: change.rgba,
        });
    carried.into_iter().chain(within).collect()
}

/// An icon that gives no size is as large as a line of text is high.
fn place_icon(lines: &mut Vec<InlineLine>, spec: &InlineLayoutSpec<'_>, icon: InlineIcon) {
    let line_height = line_height_for_font_size(spec.font_size, spec.smooth_scaling)
        .unwrap_or(spec.font_size)
        / spec.icon_scale;
    let (width, height) = icon.size(line_height);
    let (width, height) = (width * spec.icon_scale, height * spec.icon_scale);
    let item = InlineItem::Icon(icon);
    place(lines, spec, true, item, width, height);
}

fn text_chunks(text: &str, word_wrap: bool) -> Vec<&str> {
    if text.is_empty() {
        Vec::new()
    } else if word_wrap {
        text.split_inclusive(char::is_whitespace).collect()
    } else {
        vec![text]
    }
}

fn place(
    lines: &mut Vec<InlineLine>,
    spec: &InlineLayoutSpec<'_>,
    breakable: bool,
    item: InlineItem,
    width: f32,
    height: f32,
) {
    let wrap_width = spec.wrap_width - spec.line_indent(lines.len() - 1);
    let line = lines.last_mut().expect("layout keeps one line");
    if spec.word_wrap && breakable && line.width > 0.0 && line.width + width > wrap_width {
        lines.push(InlineLine::default());
    }
    let line = lines.last_mut().expect("layout keeps one line");
    line.items.push(PlacedItem {
        item,
        x: line.width,
        width,
        height,
    });
    line.width += width;
}
