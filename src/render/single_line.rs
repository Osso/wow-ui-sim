//! The one line a FontString with word wrap off and no non-space wrap draws
//! (clean-room answer 205). Text sizes are in FontString units.

use crate::font::{WowFontSystem, line_height_for_font_size};
use crate::render::inline_markup::has_inline_icons;
use crate::render::wow_markup::{ColorToken, read_color_escape};
use crate::widget::{AttributeValue, Frame, WidgetType};

const DOTS: &str = "...";

pub fn draws_one_line(frame: &Frame) -> bool {
    frame.widget_type == WidgetType::FontString
        && !frame.word_wrap
        && !matches!(
            frame.attributes.get("__non_space_wrap"),
            Some(AttributeValue::Boolean(true))
        )
}

/// The width the text of `frame` is laid out in, in FontString units before
/// its text scale; none when the text sets it. `rect_width` is on screen.
pub fn constrained_width(frame: &Frame, rect_width: impl FnOnce() -> f32) -> Option<f32> {
    if !frame.text_width_is_constrained() {
        return None;
    }
    Some(if frame.has_pinned_horizontal_span() {
        rect_width() / frame.effective_scale.max(1e-6)
    } else {
        frame.width
    })
}

/// The explicit or anchored height of `frame`, whose rectangle is `rect_height`
/// high on screen; none when only the text sets it.
pub fn bounding_height(frame: &Frame, rect_height: f32) -> Option<f32> {
    let height = rect_height / frame.effective_scale.max(1e-6);
    let from_text = frame.height_is_text_auto && (height - frame.height).abs() <= 0.01;
    (!from_text).then_some(height)
}

/// The line limit: `maxLines`, else the lines that fit in `height`. 0 is none.
/// The automatic height of a one-line FontString holds one line.
pub fn permitted_lines(frame: &Frame, height: Option<f32>) -> u32 {
    if frame.max_lines > 0 {
        return frame.max_lines;
    }
    match height.filter(|height| *height > 0.0) {
        Some(height) => lines_that_fit(frame, height),
        None => u32::from(draws_one_line(frame)),
    }
}

/// Line n fits when n line heights and n - 1 spacings are not higher than
/// `height`. One line always counts.
fn lines_that_fit(frame: &Frame, height: f32) -> u32 {
    let line_height = line_height_for_font_size(frame.font_size, frame.font_string_smooth_scaling);
    let Some(line_height) = line_height else {
        return 0;
    };
    let text_scale = (frame.text_scale as f32).max(f32::MIN_POSITIVE);
    let spacing = frame.text_line_spacing;
    let lines = (height / text_scale + spacing + 0.01) / (line_height + spacing);
    (lines as u32).max(1)
}

/// The widest line of `text`, or of `markup` when the text holds icons, broken
/// at its newlines and, with a `wrap_width`, between words.
pub fn widest_line_width(
    fonts: &mut WowFontSystem,
    (text, markup): (&str, Option<&str>),
    (font, font_size): (Option<&str>, f32),
    wrap_width: Option<f32>,
) -> f32 {
    let Some(markup) = markup else {
        return fonts.widest_line_width(text, font, font_size, wrap_width);
    };
    let wrap = crate::render::indented_wrap::Wrap::from(wrap_width);
    let block = fonts.lay_out_markup(markup, font, font_size, wrap, false);
    block.map_or(0.0, |block| {
        let widths = block.lines.iter().map(|line| line.width);
        widths.fold(0.0, f32::max)
    })
}

/// The text of one FontString and what limits it.
pub struct Line<'a> {
    pub text: &'a str,
    pub font: Option<&'a str>,
    pub font_size: f32,
    /// The explicit or anchored width; none when the text sets it.
    pub width: Option<f32>,
    /// [`permitted_lines`].
    pub lines: u32,
}

pub struct DrawnLine {
    /// The first line, with "..." where text was cut.
    pub text: String,
    pub width: f32,
    /// The visible characters before "...".
    pub kept: Option<usize>,
}

pub fn drawn_line(fonts: &mut WowFontSystem, line: &Line<'_>) -> DrawnLine {
    let first = first_line(line.text);
    // The two tests of `IsTruncated()`: the lines, then the width of each.
    let cut = line.font.is_some()
        && line.width.is_none_or(|width| width > 0.0)
        && (line.lines > 0 && hard_line_count(line.text) > line.lines as usize
            || line
                .width
                .is_some_and(|width| overflows(fonts, line, line.text, width)));
    let text = match line.width {
        _ if !cut => first.to_string(),
        Some(width) => longest_fit(fonts, line, first, width),
        None => with_dots(first),
    };
    let kept = cut.then(|| visible_length(&text) - DOTS.len());
    let width = text_width(fonts, line, &text);
    DrawnLine { text, width, kept }
}

fn text_width(fonts: &mut WowFontSystem, line: &Line<'_>, text: &str) -> f32 {
    let visible = crate::render::strip_wow_markup(text);
    if has_inline_icons(text) {
        let pair = (visible.as_str(), Some(text));
        return widest_line_width(fonts, pair, (line.font, line.font_size), None);
    }
    fonts.measure_text_width(&visible, line.font, line.font_size)
}

/// Whether a line of `text` leaves `width`, as `IsTruncated()` measures it.
fn overflows(fonts: &mut WowFontSystem, line: &Line<'_>, text: &str, width: f32) -> bool {
    let visible = crate::render::strip_wow_markup(text);
    let pair = (visible.as_str(), has_inline_icons(text).then_some(text));
    widest_line_width(fonts, pair, (line.font, line.font_size), None) > width + 0.01
}

/// The longest start of `first` that fits `width` with "..." after it. Where
/// not even "..." fits, it is "..." alone, which the FontString clips.
fn longest_fit(fonts: &mut WowFontSystem, line: &Line<'_>, first: &str, width: f32) -> String {
    let visible = units(first).filter(|(.., unit)| matches!(unit, Unit::Visible));
    let ends: Vec<usize> = std::iter::once(0)
        .chain(visible.map(|(_, end, _)| end))
        .collect();
    let fitting =
        ends.partition_point(|&end| !overflows(fonts, line, &with_dots(&first[..end]), width));
    with_dots(&first[..ends[fitting.saturating_sub(1)]])
}

enum Unit {
    Visible,
    Color,
    ColorEnd,
    Link,
    Newline,
}

/// The character or escape at the start of `rest`, and its length in bytes.
fn read_unit(rest: &str) -> (usize, Unit) {
    match read_color_escape(rest) {
        Some((length, ColorToken::Reset)) => return (length, Unit::ColorEnd),
        Some((length, _)) => return (length, Unit::Color),
        None => {}
    }
    let mut chars = rest.chars();
    let first = chars.next().unwrap_or_default();
    if first == '\n' {
        return (1, Unit::Newline);
    }
    if first != '|' {
        return (first.len_utf8(), Unit::Visible);
    }
    match chars.next() {
        Some('n') => (2, Unit::Newline),
        Some('h') => (2, Unit::Link),
        Some('H') => (through(rest, "|h"), Unit::Link),
        Some('T') => (through(rest, "|t"), Unit::Visible),
        Some('A') => (through(rest, "|a"), Unit::Visible),
        Some('K') => (through(rest, "|k"), Unit::Visible),
        Some('4') => (through(rest, ";"), Unit::Visible),
        Some('|') => (2, Unit::Visible),
        _ => (1, Unit::Visible),
    }
}

/// Bytes of the escape `rest` up to and including `end`; all of it without one.
fn through(rest: &str, end: &str) -> usize {
    rest[2..]
        .find(end)
        .map_or(rest.len(), |at| 2 + at + end.len())
}

fn units(text: &str) -> impl Iterator<Item = (usize, usize, Unit)> + '_ {
    let mut start = 0;
    std::iter::from_fn(move || {
        (start < text.len()).then(|| {
            let (length, unit) = read_unit(&text[start..]);
            let at = start;
            start += length;
            (at, start, unit)
        })
    })
}

/// `text` before its first newline.
fn first_line(text: &str) -> &str {
    let newline = units(text).find(|(.., unit)| matches!(unit, Unit::Newline));
    newline.map_or(text, |(start, ..)| &text[..start])
}

/// The lines its newlines give `text`; a newline at the end adds none.
fn hard_line_count(text: &str) -> usize {
    let visible = crate::render::strip_wow_markup(text);
    let visible = visible.strip_suffix('\n').unwrap_or(&visible);
    visible.split('\n').count()
}

/// Whether a `|H` link of `text` still waits for its closing `|h`.
fn link_is_open(text: &str) -> bool {
    let marks = units(text).filter(|(.., unit)| matches!(unit, Unit::Link));
    marks.count() % 2 == 1
}

fn visible_length(text: &str) -> usize {
    crate::render::strip_wow_markup(text).chars().count()
}

/// The colors `text` opens and does not close.
fn open_colors(text: &str) -> usize {
    units(text).fold(0, |open: usize, (.., unit)| match unit {
        Unit::Color => open + 1,
        Unit::ColorEnd => open.saturating_sub(1),
        _ => open,
    })
}

/// `prefix`, its open link and colors closed, then "...".
fn with_dots(prefix: &str) -> String {
    let link = if link_is_open(prefix) { "|h" } else { "" };
    let colors = "|r".repeat(open_colors(prefix));
    format!("{prefix}{link}{colors}{DOTS}")
}
