//! The text a FontString draws, with "..." where it does not fit
//! (clean-room answers 205 and 206). Text sizes are in FontString units.

use crate::font::{LineMetrics, TextFace, WowFontSystem, line_metrics};
use crate::render::indented_wrap::{SIZE_TOLERANCE, Wrap, line_room};
use crate::render::inline_layout::InlineLine;
use crate::render::inline_markup::{InlinePiece, has_inline_icons, split_inline_markup};
use crate::render::wow_markup::{ColorToken, read_color_escape};
use crate::widget::{AttributeValue, Frame, WidgetType};

const DOTS: &str = "...";

pub fn non_space_wraps(frame: &Frame) -> bool {
    matches!(
        frame.attributes.get("__non_space_wrap"),
        Some(AttributeValue::Boolean(true))
    )
}

/// Whether `frame` is a FontString with word wrap off. Non-space wrap does not
/// change the stop after line 1 (answer 277 c).
fn draws_one_line(frame: &Frame) -> bool {
    frame.widget_type == WidgetType::FontString && !frame.word_wrap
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
    let from_text = frame.height_is_text_auto && (height - frame.height).abs() <= SIZE_TOLERANCE;
    (!from_text).then_some(height)
}

/// The line limit: with `maxLines`, the lines that fit in its height, else
/// those that fit in `height`. 0 is none. The automatic height of a one-line
/// FontString holds one line.
pub fn permitted_lines(frame: &Frame, height: Option<f32>, ppu: f32) -> u32 {
    if frame.max_lines > 0 {
        return lines_in_max_height(frame, ppu);
    }
    match height.filter(|height| *height > 0.0) {
        Some(height) => lines_that_fit(frame, height, ppu),
        None => u32::from(draws_one_line(frame)),
    }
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

fn lines_that_fit(frame: &Frame, height: f32, ppu: f32) -> u32 {
    let text_scale = (frame.text_scale as f32).max(f32::MIN_POSITIVE);
    measured_line(frame, ppu).map_or(0, |line| lines_in(height / text_scale, line))
}

/// The permitted height of `maxLines` is that many times a line and a spacing.
/// That spacing is rounded up to a pixel at effective scale 1 and scaled then,
/// so at other scales the lines that fit can differ from `maxLines`
/// (answer 213).
fn lines_in_max_height(frame: &Frame, ppu: f32) -> u32 {
    let Some(line) = measured_line(frame, ppu) else {
        return frame.max_lines;
    };
    let rule = frame.line_rule(ppu);
    let spacing = line_metrics(frame.font_size, frame.text_line_spacing, rule)
        .map_or(0.0, |line| line.spacing);
    let text_scale = (frame.text_scale as f32).max(f32::MIN_POSITIVE);
    let allowance = frame.max_lines as f32 * (line.height + spacing / text_scale);
    lines_in(allowance, line)
}

/// The metrics of one line, in the units of measurement.
fn measured_line(frame: &Frame, ppu: f32) -> Option<LineMetrics> {
    let rule = frame.measured_line_rule(ppu);
    line_metrics(frame.font_size, frame.spacing_before_text_scale(), rule)
}

/// Line n fits when n line heights and n - 1 spacings are not higher than
/// `height`. One line always counts.
fn lines_in(height: f32, line: LineMetrics) -> u32 {
    let lines = (height + line.spacing + SIZE_TOLERANCE) / (line.height + line.spacing);
    (lines as u32).max(1)
}

/// The widest line of `text`, or of `markup` when the text holds icons, broken
/// at its newlines and, with a `wrap_width`, between words.
pub fn widest_line_width(
    fonts: &mut WowFontSystem,
    (text, markup): (&str, Option<&str>),
    face: &TextFace<'_>,
    wrap_width: Option<f32>,
) -> f32 {
    let Some(markup) = markup else {
        return fonts.widest_line_width(text, face, wrap_width);
    };
    let wrap = (Wrap::from(wrap_width), cosmic_text::Wrap::Word);
    markup_extent(fonts, markup, face, wrap, |line| line.width).0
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

/// The widest line by `line_width` and the line count of text with icons.
fn markup_extent(
    fonts: &mut WowFontSystem,
    markup: &str,
    face: &TextFace<'_>,
    wrap: (Wrap, cosmic_text::Wrap),
    line_width: impl Fn(&InlineLine) -> f32,
) -> (f32, usize) {
    let block = fonts.lay_out_markup(markup, face, wrap);
    block.map_or((0.0, 0), |block| {
        let widths = block.lines.iter().map(line_width);
        let widest = widths.fold(0.0, f32::max) + face.line_start();
        (widest, block.lines.len())
    })
}

/// The text of one FontString and what limits it.
pub struct Line<'a> {
    pub text: &'a str,
    /// The font and the rule that measures it. Without a path nothing is cut.
    pub face: TextFace<'a>,
    /// The explicit or anchored width; none when the text sets it.
    pub width: Option<f32>,
    /// [`permitted_lines`].
    pub lines: u32,
    pub word_wrap: bool,
    pub non_space_wrap: bool,
    /// Offset of the wrapped lines after the first.
    pub indent: f32,
}

pub struct DrawnLine {
    /// The text to draw; the first line only with word wrap off.
    pub text: String,
    /// The widest drawn line of cut text whose width the text sets, else 0.
    pub width: f32,
    pub cut: Option<Cut>,
}

/// Where the text was cut.
#[derive(Clone, Copy)]
pub struct Cut {
    /// The visible characters before the dots.
    pub kept: usize,
    /// The characters the dots take.
    pub dots: usize,
}

/// Whether text leaves the limits of a FontString: the test of `IsTruncated()`
/// and of the cut. `width` is their [`line_room`]. `line_count` does not count a newline at the end.
pub fn leaves_limits(
    (width, lines, non_space_wrap): (Option<f32>, u32, bool),
    line_count: impl FnOnce() -> usize,
    widest: impl FnOnce() -> f32,
) -> bool {
    lines > 0 && line_count() > lines as usize
        || !non_space_wrap && width.is_some_and(|width| widest() > width)
}

/// The whole text with "..." where it leaves the limits of `line`, also on a line
/// that is not drawn: `GetStringWidth` measures this copy (answers 420 and 471).
pub(crate) fn cut_copy(fonts: &mut WowFontSystem, line: &Line<'_>) -> (String, Option<Cut>) {
    if can_cut(line) && !fits(fonts, line, line.text) {
        cut_text(fonts, line, line.text)
    } else {
        (line.text.to_string(), None)
    }
}

/// The one cut function, for word wrap on and off.
pub fn drawn_line(fonts: &mut WowFontSystem, line: &Line<'_>) -> DrawnLine {
    let (mut text, mut cut) = cut_copy(fonts, line);
    let drawn = first_line(&text).len();
    if !line.word_wrap && drawn < text.len() {
        // The dots are on a line that is not drawn (answer 420, B 1).
        text.truncate(drawn);
        cut = None;
    }
    let width = match (cut, line.width) {
        (Some(_), None) => widest_drawn(fonts, line, &text),
        _ => 0.0,
    };
    DrawnLine { text, width, cut }
}

/// Whether any limit of `line` can cut; without one nothing is measured.
fn can_cut(line: &Line<'_>) -> bool {
    line.face.path.is_some()
        && line.width.is_none_or(|width| width > 0.0)
        && (line.lines > 0 || line.width.is_some() && !line.non_space_wrap)
}

fn fits(fonts: &mut WowFontSystem, line: &Line<'_>, text: &str) -> bool {
    let room = line.width.map(|width| line_room(width, &line.face));
    let limits = (room, line.lines, line.non_space_wrap);
    if line.width.is_none() {
        return !leaves_limits(limits, || hard_line_count(text), || 0.0);
    }
    let (widest, count) = extent(fonts, line, text);
    !leaves_limits(limits, || count, || widest)
}

/// The widest line of `text` and its line count, from one layout.
fn extent(fonts: &mut WowFontSystem, line: &Line<'_>, text: &str) -> (f32, usize) {
    let wraps = line.word_wrap || line.non_space_wrap;
    let wrap = Wrap {
        width: line.width.filter(|_| wraps),
        indent: line.indent,
        max_lines: 0,
    };
    if has_inline_icons(text) {
        let markup = text.strip_suffix('\n').unwrap_or(text);
        let breaks = if line.non_space_wrap {
            cosmic_text::Wrap::WordOrGlyph
        } else {
            cosmic_text::Wrap::Word
        };
        return markup_extent(fonts, markup, &line.face, (wrap, breaks), |line| line.width);
    }
    let visible = crate::render::strip_wow_markup(text);
    let visible = visible.strip_suffix('\n').unwrap_or(&visible);
    plain_extent(fonts, visible, (&line.face, line.non_space_wrap), wrap)
}

fn plain_extent(
    fonts: &mut WowFontSystem,
    visible: &str,
    (face, glyph_wrap): (&TextFace<'_>, bool),
    wrap: Wrap,
) -> (f32, usize) {
    let (widest, count) = fonts.line_extent(visible, face, (wrap.width, glyph_wrap));
    if wrap.indent <= 0.0 || wrap.width.is_none() {
        return (widest, count);
    }
    let indented = fonts.measure_text_layout(visible, face, wrap, 0.0);
    (widest, indented.1)
}

/// The longest start of `body` that fits with "..." after it. The client takes
/// characters from the end until the rest fits (answers 206, 419 and 420).
///
/// Of the starts of one line at [`cut_positions`], each shorter one fits too, and
/// so do the lines before a line that can hold "...". A part of an icon escape or
/// of `|n` is raw characters, which are wider than the text before the escape. So
/// only the escape at the longest such start can leave a part.
fn cut_text(fonts: &mut WowFontSystem, line: &Line<'_>, body: &str) -> (String, Option<Cut>) {
    let lines = cut_positions(body);
    let starts: Vec<usize> = lines.iter().map(|ends| ends[0]).collect();
    let Some(last) = fitting_ends(fonts, line, body, &starts).checked_sub(1) else {
        return fitting_dots(fonts, line, &body[..starts[0]]);
    };
    let whole = last_fitting(fonts, line, body, &lines[last]).unwrap_or(starts[last]);
    let parts = escape_parts(body, whole);
    let end = last_fitting(fonts, line, body, &parts).unwrap_or(whole);
    let prefix = &body[..end];
    let cut = Cut {
        kept: visible_length(trim_one_space(prefix)),
        dots: DOTS.len(),
    };
    (with_dots(prefix), Some(cut))
}

/// The last of `ends`, in rising order, at which `body` fits with "...".
fn last_fitting(
    fonts: &mut WowFontSystem,
    line: &Line<'_>,
    body: &str,
    ends: &[usize],
) -> Option<usize> {
    let fitting = fitting_ends(fonts, line, body, ends);
    fitting.checked_sub(1).map(|last| ends[last])
}

/// How many of `ends` fit; those that fit come first.
fn fitting_ends(fonts: &mut WowFontSystem, line: &Line<'_>, body: &str, ends: &[usize]) -> usize {
    ends.partition_point(|&end| fits(fonts, line, &with_dots(&body[..end])))
}

/// The byte offsets `body` can be cut at outside icon escapes and `|n`, for each
/// of its lines: before each character, icon or newline that shows, and at its
/// end. A cut inside a color or link code is never the longest: the complete code
/// takes no width. The two cuts at `||` draw the same.
fn cut_positions(body: &str) -> Vec<Vec<usize>> {
    let mut lines = Vec::new();
    let mut ends = Vec::new();
    for (start, _, unit) in units(body) {
        match unit {
            Unit::Visible | Unit::Icon => ends.push(start),
            Unit::Newline => {
                ends.push(start);
                lines.push(std::mem::take(&mut ends));
            }
            Unit::Color | Unit::ColorEnd | Unit::Link => {}
        }
    }
    ends.push(body.len());
    lines.push(ends);
    lines
}

/// The byte offsets inside the icon escape or `|n` at `start` of `body`; none
/// without one there.
fn escape_parts(body: &str, start: usize) -> Vec<usize> {
    let rest = &body[start..];
    let (length, Unit::Icon | Unit::Newline) = read_unit(rest) else {
        return Vec::new();
    };
    let characters = rest[..length].char_indices().skip(1);
    characters.map(|(at, _)| start + at).collect()
}

/// Not even "..." fits the width: as many dots as fit, the others on the next
/// rows as far as wrapping and the line limit permit (answer 206, point 6).
/// `lead` holds the escapes before the text.
fn fitting_dots(fonts: &mut WowFontSystem, line: &Line<'_>, lead: &str) -> (String, Option<Cut>) {
    let width = line
        .width
        .map_or(f32::MAX, |width| line_room(width, &line.face));
    let per_row = (1..DOTS.len())
        .rev()
        .find(|&n| fonts.measure_text_width(&DOTS[..n], &line.face) <= width);
    let rows = match (line.word_wrap || line.non_space_wrap, line.lines) {
        (false, _) => 1,
        (true, 0) => DOTS.len(),
        (true, lines) => lines as usize,
    };
    let dots = per_row.map_or(String::new(), |n| dot_rows(n, rows));
    let cut = Cut {
        kept: 0,
        dots: dots.len(),
    };
    (close(lead, &dots), Some(cut))
}

/// Up to `rows` rows of `per_row` dots from the three of "...".
fn dot_rows(per_row: usize, rows: usize) -> String {
    let all = DOTS.as_bytes().chunks(per_row).take(rows);
    let all = all.map(String::from_utf8_lossy);
    all.collect::<Vec<_>>().join("\n")
}

fn widest_drawn(fonts: &mut WowFontSystem, line: &Line<'_>, text: &str) -> f32 {
    if has_inline_icons(text) {
        let pair = ("", Some(text));
        return widest_line_width(fonts, pair, &line.face, None);
    }
    let visible = crate::render::strip_wow_markup(text);
    visible
        .split('\n')
        .map(|row| fonts.measure_text_width(row, &line.face))
        .fold(0.0, f32::max)
}

enum Unit {
    Visible,
    /// A complete `|T` or `|A` escape.
    Icon,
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
        Some('T') => icon_unit(rest, "|t"),
        Some('A') => icon_unit(rest, "|a"),
        Some('K') => (through(rest, "|k"), Unit::Visible),
        Some('4') => (through(rest, ";"), Unit::Visible),
        Some('|') => (2, Unit::Visible),
        _ => (1, Unit::Visible),
    }
}

/// The icon escape at the start of `rest`, or its bar as a character: without
/// `end` at the next bar the escape is literal text (answer 419, point 4), as
/// [`split_inline_markup`] reads it.
fn icon_unit(rest: &str, end: &str) -> (usize, Unit) {
    let bar = rest[2..].find('|').map(|at| 2 + at);
    match bar.filter(|&bar| rest[bar..].starts_with(end)) {
        Some(bar) => (bar + end.len(), Unit::Icon),
        None => (1, Unit::Visible),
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

/// The characters of `text` that are drawn as letters, also those of an
/// incomplete icon escape.
fn visible_length(text: &str) -> usize {
    let pieces = split_inline_markup(text);
    let letters = pieces.iter().map(|piece| match piece {
        InlinePiece::Text(text) => text.chars().count(),
        InlinePiece::Icon(_) => 0,
    });
    letters.sum()
}

/// The colors `text` opens and does not close.
fn open_colors(text: &str) -> usize {
    units(text).fold(0, |open: usize, (.., unit)| match unit {
        Unit::Color => open + 1,
        Unit::ColorEnd => open.saturating_sub(1),
        _ => open,
    })
}

fn trim_one_space(prefix: &str) -> &str {
    prefix.strip_suffix(' ').unwrap_or(prefix)
}

/// `prefix` without one space at its end, then "...". The dots keep the color
/// and the link that are open there.
fn with_dots(prefix: &str) -> String {
    close(trim_one_space(prefix), DOTS)
}

/// `prefix` and `dots`, then the ends of the link and colors `prefix` opens.
fn close(prefix: &str, dots: &str) -> String {
    let link = if link_is_open(prefix) { "|h" } else { "" };
    let colors = "|r".repeat(open_colors(prefix));
    format!("{prefix}{dots}{link}{colors}")
}
