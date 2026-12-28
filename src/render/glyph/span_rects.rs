//! Where drawn text puts spans of its characters, for hit tests. These read the
//! layout that drawing caches; they shape nothing that was drawn before.

use std::ops::Range;

use iced::{Point, Rectangle, Size};

use super::inline_emit::{
    InlineTextRequest, LineBox, item_positions, line_boxes, text_piece_request,
};
use super::text_emit::{StyledTextRequest, laid_out_styled_text, vertical_text_offset};
use super::{CachedLayoutRun, GlyphAtlas, line_origin};
use crate::render::font::{WowFontSystem, line_height};
use crate::render::inline_layout::InlineItem;

/// The part of one line that one span covers.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SpanRect {
    /// Index of the span in the request.
    pub span: usize,
    pub rect: Rectangle,
}

/// Where [`super::emit_styled_text_quads`] draws each of `spans`, which count
/// the characters of the visible text: one rectangle per line segment.
pub fn styled_text_span_rects(
    font_system: &mut WowFontSystem,
    glyph_atlas: &mut GlyphAtlas,
    request: StyledTextRequest<'_>,
    spans: &[Range<usize>],
) -> Vec<SpanRect> {
    let shape = request.shape;
    let bounds = shape.bounds;
    let grid = glyph_atlas.pixel_grid(shape.rule);
    let Some(line_height) = line_height(shape.font_size, shape.rule) else {
        return Vec::new();
    };
    let style = request.style;
    let shape = (shape, style.outline);
    let Some((layout, _)) =
        laid_out_styled_text(glyph_atlas, font_system, shape, request.pre_stripped)
    else {
        return Vec::new();
    };
    let y_offset = vertical_text_offset(style.justify_v, bounds.height, layout.total_height);
    let mut rects = Vec::new();
    for run in &layout.runs {
        let origin = line_origin(grid, bounds, y_offset, style.justify_h, run);
        append_run_rects(&mut rects, run, origin, line_height, spans);
    }
    rects
}

fn append_run_rects(
    rects: &mut Vec<SpanRect>,
    run: &CachedLayoutRun,
    origin: Point,
    line_height: f32,
    spans: &[Range<usize>],
) {
    for (span, range) in spans.iter().enumerate() {
        let edges = run
            .glyphs
            .iter()
            .filter(|glyph| range.contains(&glyph.scalar_position))
            .map(|glyph| (glyph.left, glyph.right))
            .reduce(|all, one| (all.0.min(one.0), all.1.max(one.1)));
        if let Some((left, right)) = edges {
            let corner = Point::new(origin.x + left, origin.y + run.line_top);
            let rect = Rectangle::new(corner, Size::new(right - left, line_height));
            rects.push(SpanRect { span, rect });
        }
    }
}

/// [`styled_text_span_rects`] for text with inline icons, where
/// [`super::emit_inline_markup_quads`] draws it. `spans` count the characters
/// of the text pieces in reading order; an icon alone makes no rectangle. A
/// rectangle is as high as its line.
pub fn inline_text_span_rects(
    font_system: &mut WowFontSystem,
    glyph_atlas: &mut GlyphAtlas,
    request: &InlineTextRequest<'_>,
    snap_icon_edge: bool,
    spans: &[Range<usize>],
) -> Vec<SpanRect> {
    let Some(block) = glyph_atlas.inline_block(font_system, &request.layout_spec()) else {
        return Vec::new();
    };
    let mut rects = Vec::new();
    let grid = glyph_atlas.pixel_grid(request.rule);
    for (line, line_box) in line_boxes(request, &block, grid) {
        let line_start = rects.len();
        for (item_x, placed) in item_positions(line, line_box.x, snap_icon_edge, grid) {
            let InlineItem::Text(text) = &placed.item else {
                continue;
            };
            let bounds = line_box.text_bounds(item_x, placed.width);
            let piece = text_piece_request(request, text, bounds);
            let local = spans_from(spans, text.position);
            for found in styled_text_span_rects(font_system, glyph_atlas, piece, &local) {
                merge_into_line(&mut rects, line_start, at_line_height(found, &line_box));
            }
        }
    }
    rects
}

fn at_line_height(found: SpanRect, line_box: &LineBox) -> SpanRect {
    let rect = Rectangle {
        y: line_box.y,
        height: line_box.height,
        ..found.rect
    };
    SpanRect { rect, ..found }
}

/// `spans` counted from the character `start`.
fn spans_from(spans: &[Range<usize>], start: usize) -> Vec<Range<usize>> {
    spans
        .iter()
        .map(|span| span.start.saturating_sub(start)..span.end.saturating_sub(start))
        .collect()
}

/// Widen the rectangle of this line and span, or add it.
fn merge_into_line(rects: &mut Vec<SpanRect>, line_start: usize, found: SpanRect) {
    match rects[line_start..]
        .iter_mut()
        .find(|rect| rect.span == found.span)
    {
        Some(rect) => rect.rect = rect.rect.union(&found.rect),
        None => rects.push(found),
    }
}
