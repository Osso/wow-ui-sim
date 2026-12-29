//! Line breaking of text with inline texture and atlas escapes. Measurement,
//! drawing and hit tests lay out by these functions, so they break lines at the
//! same places.

use crate::render::font::{TextFace, WowFontSystem, line_height};
use crate::render::indented_wrap::{drawn_line_count, wrap_limit};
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
    pub(crate) face: TextFace<'a>,
    /// Units of the font size per UI unit, for the icon sizes of the escapes.
    pub(crate) icon_scale: f32,
    /// Width that word wrap breaks at, in the units of the font size.
    pub(crate) wrap_width: f32,
    pub(crate) word_wrap: bool,
    pub(crate) max_lines: u32,
    /// Indented-wrap offset in the units of the font size, or zero.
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
    /// Its drawn width.
    pub(crate) width: f32,
    /// Its width with the spaces at its end, as `GetWrappedWidth` counts it (answer 471).
    pub(crate) measured: f32,
    /// Whether word wrap ended the line.
    wrapped: bool,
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
    let line_height = line_height(spec.face.size, spec.face.rule)?;
    let mut lines = layout_inline_runs(spec, overrides, |text| {
        font_system.measure_text_advance(text, &spec.face)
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
/// `measure` gives the width of escape-free text up to the letter that follows
/// it on the line, if any.
pub(crate) fn layout_inline_runs(
    spec: &InlineLayoutSpec<'_>,
    overrides: &QualityOverrides,
    mut measure: impl FnMut((&str, Option<char>)) -> f32,
) -> Vec<InlineLine> {
    let mut lines = vec![InlineLine::default()];
    let split = |run: &InlineTextRun<'_>| split_inline_markup_with_colors(run.text, overrides);
    let runs: Vec<_> = spec.runs.iter().map(split).collect();
    let mut following = runs.iter().flat_map(|(pieces, _)| pieces).skip(1);
    let mut run_start = 0;
    for (run, (pieces, colors)) in spec.runs.iter().zip(&runs) {
        let mut position = 0;
        for piece in pieces {
            let after = following.next().and_then(first_letter);
            match piece {
                InlinePiece::Text(text) => {
                    let piece = RunPiece {
                        text,
                        after,
                        position,
                        run_start,
                        color: run.color,
                        colors,
                    };
                    place_text(&mut lines, spec, piece, &mut measure);
                    position += text.chars().count();
                }
                InlinePiece::Icon(icon) => place_icon(&mut lines, spec, icon.clone()),
            }
        }
        run_start += position;
    }
    drop_end_spaces(&mut lines, spec, &mut measure);
    lines
}

/// The letter `piece` puts next to the text before it: none for an icon and for
/// a line break.
fn first_letter(piece: &InlinePiece) -> Option<char> {
    match piece {
        InlinePiece::Text(text) => text.chars().next().filter(|&letter| letter != '\n'),
        InlinePiece::Icon(_) => None,
    }
}

/// A text piece of a run: `position` is its first character in the run's
/// visible text, which the run's color changes count in.
struct RunPiece<'a> {
    text: &'a str,
    /// The letter after the piece on its last line.
    after: Option<char>,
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
    measure: &mut impl FnMut((&str, Option<char>)) -> f32,
) {
    let mut position = piece.position;
    let mut paragraphs = piece.text.split('\n').peekable();
    while let Some(paragraph) = paragraphs.next() {
        let paragraph_after = piece.after.filter(|_| paragraphs.peek().is_none());
        let mut rest = paragraph;
        for chunk in text_chunks(paragraph, spec.word_wrap) {
            rest = &rest[chunk.len()..];
            let length = chunk.chars().count();
            let item = InlineItem::Text(InlineText {
                text: chunk.to_string(),
                color: piece.color,
                colors: span_colors(piece.colors, position, length),
                position: piece.run_start + position,
            });
            let width = measure((chunk, rest.chars().next().or(paragraph_after)));
            let word = chunk.trim_end();
            // The space at a break takes no room (answer 291).
            let blank = chunk[word.len()..].chars().next();
            let needed = match blank {
                Some(_) if word.is_empty() => None,
                Some(_) if crosses(lines, spec, width) => Some(measure((word, blank))),
                _ => Some(width),
            };
            place(lines, spec, needed, item, (width, 0.0));
            position += length;
        }
        if paragraphs.peek().is_some() {
            lines.push(InlineLine::default());
            position += 1;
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
        rgb: change.rgb,
    });
    let within = changes[first..]
        .iter()
        .take_while(|change| change.scalar_position < start + length)
        .map(|change| InlineColorChange {
            scalar_position: change.scalar_position - start,
            rgb: change.rgb,
        });
    carried.into_iter().chain(within).collect()
}

/// An icon that gives no size is as large as a line of text is high.
fn place_icon(lines: &mut Vec<InlineLine>, spec: &InlineLayoutSpec<'_>, icon: InlineIcon) {
    let line = line_height(spec.face.size, spec.face.rule).unwrap_or(spec.face.size);
    let (width, height) = icon.size(line / spec.icon_scale);
    let (width, height) = (width * spec.icon_scale, height * spec.icon_scale);
    let item = InlineItem::Icon(icon);
    place(lines, spec, Some(width), item, (width, height));
}

/// The parts of `text` between its line breaks, those of plain text.
fn text_chunks(text: &str, word_wrap: bool) -> Vec<&str> {
    if text.is_empty() {
        return Vec::new();
    }
    if !word_wrap {
        return vec![text];
    }
    let mut start = 0;
    let ends = unicode_linebreak::linebreaks(text).map(|(end, _)| end);
    ends.map(|end| &text[std::mem::replace(&mut start, end)..end])
        .collect()
}

/// Take the spaces at a break out of the drawn width of the line, and those that end
/// a paragraph past the wrap limit (answer 291). The measured width keeps them.
fn drop_end_spaces(
    lines: &mut [InlineLine],
    spec: &InlineLayoutSpec<'_>,
    measure: &mut impl FnMut((&str, Option<char>)) -> f32,
) {
    for (index, line) in lines.iter_mut().enumerate() {
        line.measured = line.width;
        if spec.word_wrap && (line.wrapped || line.width > line_limit(spec, index)) {
            line.width = width_without_end_spaces(line, measure);
        }
    }
}

fn width_without_end_spaces(
    line: &InlineLine,
    measure: &mut impl FnMut((&str, Option<char>)) -> f32,
) -> f32 {
    for placed in line.items.iter().rev() {
        let InlineItem::Text(InlineText { text, .. }) = &placed.item else {
            return placed.x + placed.width;
        };
        let word = text.trim_end();
        match text[word.len()..].chars().next() {
            None => return placed.x + placed.width,
            blank if !word.is_empty() => return placed.x + measure((word, blank)),
            _ => {}
        }
    }
    line.width
}

/// The width that the items of line `index` may take.
fn line_limit(spec: &InlineLayoutSpec<'_>, index: usize) -> f32 {
    wrap_limit(spec.wrap_width, &spec.face) - spec.line_indent(index)
}

/// Whether an item that needs `width` crosses the end of the last line.
fn crosses(lines: &[InlineLine], spec: &InlineLayoutSpec<'_>, width: f32) -> bool {
    let line = lines.last().expect("layout keeps one line");
    spec.word_wrap && line.width > 0.0 && line.width + width > line_limit(spec, lines.len() - 1)
}

/// Add an item to the last line, or to a new one when the width it needs to
/// stay on the line is not there. Without one it always stays.
fn place(
    lines: &mut Vec<InlineLine>,
    spec: &InlineLayoutSpec<'_>,
    needed: Option<f32>,
    item: InlineItem,
    (width, height): (f32, f32),
) {
    if needed.is_some_and(|needed| crosses(lines, spec, needed)) {
        lines.last_mut().expect("layout keeps one line").wrapped = true;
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
