//! Content-relative EditBox caret and selection geometry from the renderer's shaping inputs.

#[cfg(not(feature = "client-wrath"))]
use sim_base::render::editbox_layout::CaretStop;
#[cfg(not(feature = "client-wrath"))]
use sim_base::render::editbox_layout::caret_stops;
use sim_base::render::editbox_layout::row_start;
#[cfg(not(feature = "client-wrath"))]
use sim_base::render::editbox_layout::row_starts;
#[cfg(not(feature = "client-wrath"))]
pub(crate) mod letters;

use std::ops::Range;

use cosmic_text::{Buffer, Cursor, LayoutGlyph, LayoutRun};

use super::font::{TextFace, WowFontSystem, line_height, spaced_text_height};
use super::indented_wrap::wrap_limit;
use super::inline_markup::WindowShape;
use super::letter_steps::{ShapeLimits, line_width};
use crate::widget::editbox::EditBoxLayoutInput;
use crate::widget::{EditBoxPresentation, TextJustify};

pub(crate) struct EditBoxLayoutRequest<'a> {
    /// Raw logical text, before WoW markup processing.
    pub(crate) text: &'a str,
    /// Its size is the actual pixel size; no additional UI scale is applied here.
    pub(crate) face: TextFace<'a>,
    pub(crate) content_width: f32,
    pub(crate) content_height: f32,
    pub(crate) word_wrap: bool,
    pub(crate) line_spacing: f32,
    pub(crate) justify_h: TextJustify,
    pub(crate) justify_v: TextJustify,
    pub(crate) cursor_scalar: usize,
}

pub(crate) struct PreparedEditBoxLayout {
    pub buffer: Buffer,
    /// Content-relative x/top/height pixels, before viewport clipping.
    pub cursor: Option<(f32, f32, f32)>,
    pub scroll_text_height: Option<f32>,
}

/// A selected part of one line in content-relative pixels, before viewport clipping.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SelectionRect {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

pub(crate) fn layout_request(input: &EditBoxLayoutInput) -> EditBoxLayoutRequest<'_> {
    let settings = input.settings;
    let (_, _, width, height) = settings.content_bounds();
    EditBoxLayoutRequest {
        text: input.text.as_deref().unwrap_or_default(),
        face: TextFace {
            path: input.font.as_deref(),
            size: settings.font_size,
            outline: settings.outline,
            shadow_room: settings.shadow_room,
            rule: settings.rule,
            window: WindowShape::STANDARD,
        },
        content_width: width,
        content_height: height,
        word_wrap: settings.word_wrap,
        line_spacing: settings.spacing,
        justify_h: settings.justify_h,
        justify_v: settings.justify_v,
        cursor_scalar: input.cursor,
    }
}

/// The rectangles behind the letters `selected` of the drawn text, one for each line.
pub fn editbox_selection_rects(
    fonts: &mut WowFontSystem,
    presentation: &EditBoxPresentation,
    selected: Range<usize>,
) -> Vec<SelectionRect> {
    let (Some(input), Some(buffer)) = (&presentation.input, &presentation.shaped_text) else {
        return Vec::new();
    };
    selection_rects(fonts, &layout_request(input), buffer, selected).unwrap_or_default()
}

/// Left is the measured width before the selected part, width its own measured width, and
/// height the step between lines (answers 289, 444 and 495).
pub(crate) fn selection_rects(
    fonts: &mut WowFontSystem,
    request: &EditBoxLayoutRequest<'_>,
    buffer: &Buffer,
    selected: Range<usize>,
) -> Option<Vec<SelectionRect>> {
    let line_height = valid_line_height(fonts, request)?;
    let visible = super::strip_wow_markup(request.text);
    let cursor =
        |scalar| cursor_at_visible_byte(buffer, visible_prefix_bytes(request, &visible, scalar)?);
    let selected = cursor(selected.start)?..cursor(selected.end)?;
    let space = fonts.measure_text_width(" ", &request.face);
    let runs: Vec<_> = buffer.layout_runs().collect();
    let total_height = glyph_total_height(&runs, line_height, request.line_spacing)?;
    let top = justify_offset(request.justify_v, request.content_height - total_height);
    let line_start = request.face.line_start();
    let line_rect = |(index, run): (usize, &LayoutRun<'_>)| {
        let (x, width) = match selected_part(run, &selected)? {
            SelectedPart::Letters { x, width } => (x, width + line_start),
            SelectedPart::LineEnd => (run.line_w, space),
        };
        let shift = if x > 0.0 { line_start } else { 0.0 };
        Some(SelectionRect {
            x: horizontal_offset(request, line_width(run, buffer)) + shift + x,
            y: top + run.line_top + index as f32 * request.line_spacing,
            width,
            height: run.line_height + request.line_spacing,
        })
    };
    Some(runs.iter().enumerate().filter_map(line_rect).collect())
}

enum SelectedPart {
    Letters {
        x: f32,
        width: f32,
    },
    /// Only the newline after the line; it is as wide as one space.
    LineEnd,
}

fn selected_part(run: &LayoutRun<'_>, selected: &Range<Cursor>) -> Option<SelectedPart> {
    if !(selected.start.line..=selected.end.line).contains(&run.line_i) {
        return None;
    }
    let from = if run.line_i == selected.start.line {
        selected.start.index
    } else {
        0
    };
    let newline_selected = run.line_i < selected.end.line;
    let is_selected = |start| start >= from && (newline_selected || start < selected.end.index);
    let mut letters = run.glyphs.iter().filter(|glyph| is_selected(glyph.start));
    if let Some(first) = letters.next() {
        let last = letters.last().unwrap_or(first);
        let width = last.x + last.w - first.x;
        return Some(SelectedPart::Letters { x: first.x, width });
    }
    let ends_paragraph = run.glyphs.last().map_or(0, |glyph| glyph.end) == run.text.len();
    (newline_selected && ends_paragraph).then_some(SelectedPart::LineEnd)
}

/// Prepare one authoritative full-content layout for caret and glyph consumers.
pub(crate) fn prepare_editbox_layout(
    fonts: &mut WowFontSystem,
    mut request: EditBoxLayoutRequest<'_>,
    grow_scroll_content: bool,
) -> Option<PreparedEditBoxLayout> {
    let line_height = valid_line_height(fonts, &request)?;
    let visible = super::strip_wow_markup(request.text);
    let buffer = shape_content(fonts, &request, &visible)?;
    let scroll_text_height = if grow_scroll_content {
        let runs: Vec<_> = buffer.layout_runs().collect();
        glyph_total_height(&runs, line_height, request.line_spacing)
    } else {
        None
    };
    if let Some(height) = scroll_text_height {
        request.content_height = request.content_height.max(height);
    }
    let cursor = read_cursor_geometry(&buffer, &request, &visible, line_height);
    Some(PreparedEditBoxLayout {
        buffer,
        cursor,
        scroll_text_height,
    })
}

fn read_cursor_geometry(
    buffer: &Buffer,
    request: &EditBoxLayoutRequest<'_>,
    visible: &str,
    line_height: f32,
) -> Option<(f32, f32, f32)> {
    let prefix_bytes = visible_prefix_bytes(request, visible, request.cursor_scalar)?;
    let cursor = cursor_at_visible_byte(buffer, prefix_bytes)?;
    positioned_caret(buffer, request, cursor, line_height)
}

fn valid_line_height(fonts: &WowFontSystem, request: &EditBoxLayoutRequest<'_>) -> Option<f32> {
    if fonts.font_system.db().faces().next().is_none() {
        return None;
    }
    let line_height = line_height(request.face.size, request.face.rule)?;
    let dimensions = [
        line_height,
        request.content_width,
        request.content_height,
        request.line_spacing,
    ];
    if line_height <= 0.0 || dimensions.iter().any(|value| !value.is_finite()) {
        return None;
    }
    Some(line_height)
}

/// The bytes of `visible` before the letter `scalar` of the raw text.
fn visible_prefix_bytes(
    request: &EditBoxLayoutRequest<'_>,
    visible: &str,
    scalar: usize,
) -> Option<usize> {
    let raw_boundary = request
        .text
        .char_indices()
        .nth(scalar)
        .map_or(request.text.len(), |(byte, _)| byte);
    let prefix = super::strip_wow_markup(&request.text[..raw_boundary]);
    visible.starts_with(&prefix).then_some(prefix.len())
}

fn shape_content(
    fonts: &mut WowFontSystem,
    request: &EditBoxLayoutRequest<'_>,
    visible: &str,
) -> Option<Buffer> {
    let wraps = request.word_wrap && request.content_width > 0.0;
    let width = wraps.then(|| wrap_limit(request.content_width, &request.face));
    let shape = fonts.shape_text((visible, None), &request.face, ShapeLimits::wrapped(width))?;
    // The caret reads its position through an editor, which can change its buffer.
    Some(Buffer::clone(&shape))
}

fn cursor_at_visible_byte(buffer: &Buffer, mut byte: usize) -> Option<Cursor> {
    for (line_index, line) in buffer.lines.iter().enumerate() {
        let text_length = line.text().len();
        let ending_length = line.ending().as_str().len();
        if byte <= text_length {
            return Some(Cursor::new(line_index, byte));
        }
        byte = byte.checked_sub(text_length + ending_length)?;
    }
    None
}

fn positioned_caret(
    buffer: &Buffer,
    request: &EditBoxLayoutRequest<'_>,
    cursor: Cursor,
    line_height: f32,
) -> Option<(f32, f32, f32)> {
    let runs: Vec<_> = buffer.layout_runs().collect();
    let (run_index, run) = runs
        .iter()
        .enumerate()
        .rfind(|(_, run)| run.line_i == cursor.line && row_start(run) <= cursor.index)?;
    let caret_x = x_before(run, cursor.index);
    let total_height = glyph_total_height(&runs, line_height, request.line_spacing)?;
    let horizontal = horizontal_offset(request, line_width(run, buffer));
    let vertical = justify_offset(request.justify_v, request.content_height - total_height);
    // The caret stands after the measured text before it, with the room of the
    // outline and the shadow; at the start of a line there is none (answer 444).
    let shift = if caret_x > 0.0 {
        request.face.line_start()
    } else {
        0.0
    };
    let x = caret_x + shift + horizontal;
    let top = run.line_top.trunc() + run_index as f32 * request.line_spacing + vertical;
    let height = run.line_height;
    let geometry = [x, top, height];
    if height <= 0.0 || geometry.iter().any(|value| !value.is_finite()) {
        return None;
    }
    Some((x, top, height))
}

/// The x in front of the letter at byte `index` of the line, or after the last letter. It can be
/// a part of a unit, because a letter step is a whole number of screen pixels.
fn x_before(run: &LayoutRun<'_>, index: usize) -> f32 {
    let x_at = |glyph: &LayoutGlyph, part: f32| {
        let part = if glyph.level.is_rtl() {
            1.0 - part
        } else {
            part
        };
        glyph.x + glyph.w * part
    };
    let mut glyphs = run.glyphs.iter();
    if let Some(glyph) = glyphs.find(|glyph| (glyph.start..glyph.end).contains(&index)) {
        let letters = |end: usize| run.text[glyph.start..end].chars().count() as f32;
        return x_at(glyph, letters(index) / letters(glyph.end));
    }
    let last = run.glyphs.iter().max_by_key(|glyph| glyph.end);
    last.map_or(0.0, |glyph| x_at(glyph, 1.0))
}

fn glyph_total_height(runs: &[LayoutRun<'_>], line_height: f32, spacing: f32) -> Option<f32> {
    let first = runs.first()?;
    let last = runs.last()?;
    // Exact glyph.rs baseline-span formula, not font.rs's legacy false-mode
    // first-baseline measurement contribution.
    let base_height = if runs.len() <= 1 {
        line_height
    } else {
        last.line_y - first.line_y + line_height
    };
    Some(spaced_text_height(base_height, runs.len(), spacing))
}

fn horizontal_offset(request: &EditBoxLayoutRequest<'_>, run_width: f32) -> f32 {
    if request.content_width <= 0.0 {
        return 0.0;
    }
    justify_offset(request.justify_h, request.content_width - run_width)
}

fn justify_offset(justify: TextJustify, remaining: f32) -> f32 {
    match justify {
        TextJustify::Left => 0.0,
        TextJustify::Center => remaining / 2.0,
        TextJustify::Right => remaining,
    }
}
