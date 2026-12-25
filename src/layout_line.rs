use crate::LayoutRect;
use crate::widget::{Frame, LineAnchor, WidgetRegistry, WidgetType};

use super::{LayoutCache, anchor_position, compute_frame_rect_cached};

/// The anchor targets that give a line its layout rect without any `SetPoint`:
/// those of both ends, or twice that of its only end when the line has a size.
pub fn line_anchor_targets(frame: &Frame) -> Option<[u64; 2]> {
    if frame.widget_type != WidgetType::Line {
        return None;
    }
    let target = |end: &Option<LineAnchor>| end.as_ref()?.target_id;
    match (target(&frame.line_start), target(&frame.line_end)) {
        (Some(start), Some(end)) => Some([start, end]),
        (Some(only), None) | (None, Some(only)) if line_size(frame).is_some() => Some([only, only]),
        _ => None,
    }
}

/// The size a line has from `SetSize`, `SetWidth` and `SetHeight`, an atlas
/// applied with its size, or its texture file. Both dimensions are needed
/// (VERIFIED, clean-room 154).
///
/// INFERRED: a texture file supplies a dimension that is not set. Only a file
/// texture has `texture_source_dimensions` on a line.
fn line_size(frame: &Frame) -> Option<(f32, f32)> {
    let file = frame.texture_source_dimensions;
    let dimension = |set: f32, file: Option<u32>| {
        Some(set)
            .filter(|set| *set > 0.0)
            .or_else(|| file.map(|size| size as f32).filter(|size| *size > 0.0))
    };
    Some((
        dimension(frame.width, file.map(|size| size.0))?,
        dimension(frame.height, file.map(|size| size.1))?,
    ))
}

/// The bounds of the two ends, without the thickness.
///
/// VERIFIED (clean-room 152): the rect getters return these bounds. A horizontal
/// or vertical line has zero height or width.
pub(super) fn resolve_line_frame_rect(
    frame: &Frame,
    registry: &WidgetRegistry,
    screen_width: f32,
    screen_height: f32,
    cache: &mut LayoutCache,
) -> Option<LayoutRect> {
    line_anchor_targets(frame)?;
    let mut endpoint = |anchor: &Option<LineAnchor>| {
        let anchor = anchor.as_ref()?;
        let target_id = anchor.target_id?;
        let target =
            compute_frame_rect_cached(registry, target_id, screen_width, screen_height, cache);
        Some(line_endpoint(registry, frame, anchor, target.rect))
    };
    let ends = (endpoint(&frame.line_start), endpoint(&frame.line_end));
    let (start, end) = match ends {
        (Some(start), Some(end)) => (start, end),
        (start, end) => corners_from_one_end(frame, start, end)?,
    };
    Some(endpoint_bounds(start, end))
}

type Corners = ((f32, f32), (f32, f32));

/// VERIFIED (clean-room 154): a single start is the top-left corner of the rect,
/// a single end its bottom-right corner.
fn corners_from_one_end(
    frame: &Frame,
    start: Option<(f32, f32)>,
    end: Option<(f32, f32)>,
) -> Option<Corners> {
    let (width, height) = line_size(frame)?;
    let scale = frame.effective_scale;
    let (width, height) = (width * scale, height * scale);
    start
        .map(|(x, y)| ((x, y), (x + width, y + height)))
        .or_else(|| end.map(|(x, y)| ((x - width, y - height), (x, y))))
}

/// Screen position of the `anchor` end of `line` on `target`, the rect of its
/// anchor target.
///
/// VERIFIED (clean-room 126, 152): the offsets use the effective scale that the
/// line inherits from its parent, and no scale when the line ignores its parent's
/// scale. Neither the scale of `relativeTo` nor the line's own scale applies to
/// them. The rect of the target already holds its scale.
pub fn line_endpoint(
    registry: &WidgetRegistry,
    line: &Frame,
    anchor: &LineAnchor,
    target: LayoutRect,
) -> (f32, f32) {
    let offset_scale = line
        .parent_id
        .filter(|_| !line.ignore_parent_scale)
        .and_then(|parent_id| registry.get(parent_id))
        .map_or(1.0, |parent| parent.effective_scale);
    let (x, y) = anchor_position(
        anchor.point,
        target.x,
        target.y,
        target.width,
        target.height,
    );
    // WoW y offsets point up, screen y points down.
    (
        x + anchor.x_offset * offset_scale,
        y - anchor.y_offset * offset_scale,
    )
}

fn endpoint_bounds(start: (f32, f32), end: (f32, f32)) -> LayoutRect {
    LayoutRect {
        x: start.0.min(end.0),
        y: start.1.min(end.1),
        width: (end.0 - start.0).abs(),
        height: (end.1 - start.1).abs(),
    }
}
