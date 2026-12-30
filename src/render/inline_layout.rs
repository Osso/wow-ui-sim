//! Line breaking of text with inline texture and atlas escapes. Measurement,
//! drawing and hit tests lay out by these functions, so they break lines at the
//! same places.

use crate::render::font::{TextFace, WowFontSystem, line_height};
use crate::render::indented_wrap::{drawn_line_count, wrap_limit};
use crate::render::inline_markup::{InlineIcon, InlinePiece, split_inline_markup_with_colors};
use cosmic_text::Wrap;
use sim_render::wow_markup::{InlineColorChange, QualityOverrides, color_bytes};

/// Text in one color, escapes included.
pub struct InlineTextRun<'a> {
    pub text: &'a str,
    pub color: [f32; 4],
}

/// The inputs that decide where the lines of runs break.
pub(crate) struct InlineLayoutSpec<'a> {
    pub(crate) runs: &'a [InlineTextRun<'a>],
    pub(crate) face: TextFace<'a>,
    /// Width that the lines break at, in the units of the font size.
    pub(crate) wrap_width: f32,
    /// Where a line that is too wide ends. Drawing breaks between words, and between
    /// the letters of a word that is wider than a whole line.
    pub(crate) breaks: Wrap,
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

/// Escape-free text of a line: the color of the first run, and the color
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
    /// Whether the line ended because the next item did not fit.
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

/// Break the runs into lines. A line ends at a line break and, unless `breaks`
/// is none, before a word, letter or icon that would cross the right edge of the
/// bounds. R88e.6 verifies that accepted icon width enters the wrap check.
/// `measure` gives the width of escape-free text up to the letter that follows
/// it on the line, if any.
pub(crate) fn layout_inline_runs(
    spec: &InlineLayoutSpec<'_>,
    overrides: &QualityOverrides,
    mut measure: impl FnMut((&str, Option<char>)) -> f32,
) -> Vec<InlineLine> {
    let mut lines = vec![InlineLine::default()];
    let color = spec.runs.first().map_or([1.0; 4], |run| run.color);
    let (pieces, colors) = joined_runs(spec.runs, overrides);
    let mut following = pieces.iter().skip(1);
    let mut position = 0;
    for piece in &pieces {
        let after = following.next().and_then(first_letter);
        match piece {
            InlinePiece::Text(text) => {
                let piece = TextPiece {
                    text,
                    after,
                    position,
                    color,
                    colors: &colors,
                };
                place_text(&mut lines, spec, piece, &mut measure);
                position += text.chars().count();
            }
            InlinePiece::Icon(icon) => place_icon(&mut lines, spec, icon.clone()),
        }
    }
    drop_end_spaces(&mut lines, spec, &mut measure);
    lines
}

/// All runs as the pieces of one text with color changes, because a color change does not split
/// a word. The color of the first run is that of a text without a change.
fn joined_runs(
    runs: &[InlineTextRun<'_>],
    overrides: &QualityOverrides,
) -> (Vec<InlinePiece>, Vec<InlineColorChange>) {
    let mut joined = Vec::new();
    let mut changes = Vec::new();
    let mut length = 0;
    for (index, run) in runs.iter().enumerate() {
        let (pieces, colors) = split_inline_markup_with_colors(run.text, overrides);
        let own = (run.color != runs[0].color).then(|| color_bytes(run.color));
        if index > 0 {
            changes.push(InlineColorChange {
                scalar_position: length,
                rgb: own,
            });
        }
        changes.extend(colors.into_iter().map(|change| InlineColorChange {
            scalar_position: length + change.scalar_position,
            rgb: change.rgb.or(own),
        }));
        for piece in pieces {
            length += append_piece(&mut joined, piece);
        }
    }
    (joined, changes)
}

/// Add `piece`, a text to the text before it. Gives the number of its letters.
fn append_piece(joined: &mut Vec<InlinePiece>, piece: InlinePiece) -> usize {
    let InlinePiece::Text(text) = piece else {
        joined.push(piece);
        return 0;
    };
    let letters = text.chars().count();
    match joined.last_mut() {
        Some(InlinePiece::Text(before)) => before.push_str(&text),
        _ => joined.push(InlinePiece::Text(text)),
    }
    letters
}

/// The letter `piece` puts next to the text before it: none for an icon and for
/// a line break.
fn first_letter(piece: &InlinePiece) -> Option<char> {
    match piece {
        InlinePiece::Text(text) => text.chars().next().filter(|&letter| letter != '\n'),
        InlinePiece::Icon(_) => None,
    }
}

/// A text piece: `position` is its first character in the visible text of all
/// runs, which the color changes count in.
struct TextPiece<'a> {
    text: &'a str,
    /// The letter after the piece on its last line.
    after: Option<char>,
    position: usize,
    color: [f32; 4],
    colors: &'a [InlineColorChange],
}

impl TextPiece<'_> {
    /// The item of `text`, which starts at `position` in the visible text.
    fn item(&self, text: &str, position: usize) -> InlineItem {
        InlineItem::Text(InlineText {
            text: text.to_string(),
            color: self.color,
            colors: span_colors(self.colors, position, text.chars().count()),
            position,
        })
    }
}

fn place_text(
    lines: &mut Vec<InlineLine>,
    spec: &InlineLayoutSpec<'_>,
    piece: TextPiece<'_>,
    measure: &mut impl FnMut((&str, Option<char>)) -> f32,
) {
    let mut position = piece.position;
    let mut paragraphs = piece.text.split('\n').peekable();
    while let Some(paragraph) = paragraphs.next() {
        let paragraph_after = piece.after.filter(|_| paragraphs.peek().is_none());
        let mut rest = paragraph;
        for word in text_chunks(paragraph, spec.breaks) {
            let word_after = rest[word.len()..].chars().next().or(paragraph_after);
            for chunk in split_wide_word(lines, spec, (word, word_after), measure) {
                rest = &rest[chunk.len()..];
                let item = piece.item(chunk, position);
                position += chunk.chars().count();
                let chunk = (chunk, rest.chars().next().or(paragraph_after));
                place_chunk(lines, spec, chunk, item, measure);
            }
        }
        if paragraphs.peek().is_some() {
            lines.push(InlineLine::default());
            position += 1;
        }
    }
}

/// Place text that stays on one line, given with the letter after it.
fn place_chunk(
    lines: &mut Vec<InlineLine>,
    spec: &InlineLayoutSpec<'_>,
    (chunk, after): (&str, Option<char>),
    item: InlineItem,
    measure: &mut impl FnMut((&str, Option<char>)) -> f32,
) {
    let width = measure((chunk, after));
    let word = chunk.trim_end();
    // The space at a break takes no room (answer 291).
    let blank = chunk[word.len()..].chars().next();
    let needed = match blank {
        Some(_) if word.is_empty() => None,
        Some(_) if crosses(lines, spec, width) => Some(measure((word, blank))),
        _ => Some(width),
    };
    place(lines, spec, needed, item, (width, 0.0));
}

/// The letters of a word that is wider than a whole line, which then starts on a line
/// of its own, or the whole word (answers 203 and 471). `after` is the letter after it.
fn split_wide_word<'a>(
    lines: &mut Vec<InlineLine>,
    spec: &InlineLayoutSpec<'_>,
    (text, after): (&'a str, Option<char>),
    measure: &mut impl FnMut((&str, Option<char>)) -> f32,
) -> Vec<&'a str> {
    let word = text.trim_end();
    if spec.breaks != Wrap::WordOrGlyph || word.is_empty() {
        return vec![text];
    }
    let started = lines.last().is_some_and(|line| line.width > 0.0);
    let own_line = lines.len() - usize::from(!started);
    let word_after = text[word.len()..].chars().next().or(after);
    if measure((word, word_after)) <= line_limit(spec, own_line) {
        return vec![text];
    }
    if started {
        wrap_line(lines);
    }
    letters(text).collect()
}

fn letters(text: &str) -> impl Iterator<Item = &str> {
    text.char_indices()
        .map(|(start, letter)| &text[start..start + letter.len_utf8()])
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

/// The size of the face holds the text scale already, so icons take no second one.
fn place_icon(lines: &mut Vec<InlineLine>, spec: &InlineLayoutSpec<'_>, icon: InlineIcon) {
    let (width, height) = icon.size(spec.face.icon_metrics());
    let item = InlineItem::Icon(icon);
    place(lines, spec, Some(width), item, (width, height));
}

/// The parts of `text` between the places where `breaks` can end a line, those of
/// plain text.
fn text_chunks(text: &str, breaks: Wrap) -> Vec<&str> {
    if text.is_empty() {
        return Vec::new();
    }
    match breaks {
        Wrap::None => return vec![text],
        Wrap::Glyph => return letters(text).collect(),
        Wrap::Word | Wrap::WordOrGlyph => {}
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
        if spec.breaks != Wrap::None && (line.wrapped || line.width > line_limit(spec, index)) {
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
    spec.breaks != Wrap::None
        && line.width > 0.0
        && line.width + width > line_limit(spec, lines.len() - 1)
}

fn wrap_line(lines: &mut Vec<InlineLine>) {
    lines.last_mut().expect("layout keeps one line").wrapped = true;
    lines.push(InlineLine::default());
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
        wrap_line(lines);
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
