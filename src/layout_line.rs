use crate::LayoutRect;
use crate::widget::{Frame, LineAnchor, WidgetRegistry, WidgetType};

use super::{LayoutCache, anchor_position, compute_frame_rect_cached};

/// The anchor targets of a line with both ends set. Such a line has a layout
/// rect without any `SetPoint`.
pub fn line_anchor_targets(frame: &Frame) -> Option<[u64; 2]> {
    if frame.widget_type != WidgetType::Line {
        return None;
    }
    Some([
        frame.line_start.as_ref()?.target_id?,
        frame.line_end.as_ref()?.target_id?,
    ])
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
    let [start_id, end_id] = line_anchor_targets(frame)?;
    let (start, end) = (frame.line_start.as_ref()?, frame.line_end.as_ref()?);
    let mut endpoint = |anchor: &LineAnchor, target_id: u64| {
        let target =
            compute_frame_rect_cached(registry, target_id, screen_width, screen_height, cache);
        line_endpoint(registry, frame, anchor, target.rect)
    };
    Some(endpoint_bounds(
        endpoint(start, start_id),
        endpoint(end, end_id),
    ))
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
