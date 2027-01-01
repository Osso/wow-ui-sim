//! The letters of a laid-out text by place, for the text selection of a chat frame.

use std::ops::Range;

use super::{
    CaretStop, EditBoxLayoutRequest, SelectionRect, caret_stops, row_starts, selection_rects,
    shape_content,
};
use crate::render::font::WowFontSystem;

/// The letter nearest to a point.
pub(crate) struct LetterPlace {
    /// The bytes of the raw text before the letter.
    pub(crate) byte: usize,
    /// Whether the point is on the row of the letter, not beside or above it.
    pub(crate) inside: bool,
}

/// The rectangles of the raw bytes `span`, one for each row. An empty span gives the place before
/// its letter, or the end of the text, without a width. `None` for a span past the text.
pub(crate) fn letter_areas(
    fonts: &mut WowFontSystem,
    request: &EditBoxLayoutRequest<'_>,
    span: Range<usize>,
) -> Option<Vec<SelectionRect>> {
    let text = request.text;
    if span.end > text.len() {
        return None;
    }
    if span.is_empty() {
        return empty_area(fonts, request, span.start).map(|area| vec![area]);
    }
    let visible = crate::render::strip_wow_markup(text);
    let buffer = shape_content(fonts, request, &visible)?;
    let scalar = |byte| {
        request
            .text
            .char_indices()
            .take_while(|(at, _)| *at < byte)
            .count()
    };
    selection_rects(
        fonts,
        request,
        &buffer,
        scalar(span.start)..scalar(span.end),
    )
}

/// Before the next visible letter, or after the last one. A color escape has no area.
fn empty_area(
    fonts: &mut WowFontSystem,
    request: &EditBoxLayoutRequest<'_>,
    byte: usize,
) -> Option<SelectionRect> {
    let end = request.text.len();
    if byte < end
        && let Some(next) = letter_areas(fonts, request, byte..end)?.into_iter().next()
    {
        return Some(SelectionRect { width: 0.0, ..next });
    }
    let last = letter_areas(fonts, request, 0..end)?.pop()?;
    Some(SelectionRect {
        x: last.x + last.width,
        width: 0.0,
        ..last
    })
}

/// The letter at the content-relative point `(x, y)`. A point outside of the text gives the
/// nearest row, and there its first letter or the place after its last letter.
pub(crate) fn letter_at(
    fonts: &mut WowFontSystem,
    request: &EditBoxLayoutRequest<'_>,
    (x, y): (f32, f32),
) -> Option<LetterPlace> {
    let visible = crate::render::strip_wow_markup(request.text);
    let buffer = shape_content(fonts, request, &visible)?;
    let whole = 0..request.text.chars().count();
    let rows = selection_rects(fonts, request, &buffer, whole)?;
    let row = rows.iter().rposition(|rect| rect.y <= y).unwrap_or(0);
    let area = rows.get(row)?;

    let stops = caret_stops(request.text);
    let stops = row_stops(&stops, &row_starts(&buffer), row);
    let (first, ends) = stops.split_first()?;
    let passed = ends.partition_point(|end| {
        selection_rects(fonts, request, &buffer, first.scalar..end.scalar)
            .and_then(|rects| rects.first().map(|rect| rect.x + rect.width <= x))
            .unwrap_or(false)
    });
    let raw = request.text.char_indices().nth(stops[passed].scalar);
    Some(LetterPlace {
        byte: raw.map_or(request.text.len(), |(byte, _)| byte),
        inside: (area.x..area.x + area.width).contains(&x)
            && (area.y..area.y + area.height).contains(&y),
    })
}

fn row_stops<'a>(stops: &'a [CaretStop], starts: &[usize], row: usize) -> &'a [CaretStop] {
    let first_stop = |row: usize| {
        let start = starts.get(row)?;
        Some(stops.partition_point(|stop| stop.drawn_byte < *start))
    };
    let first = first_stop(row).unwrap_or(stops.len());
    &stops[first..first_stop(row + 1).unwrap_or(stops.len())]
}
