use crate::LayoutRect;
use crate::widget::{AnchorPoint, Frame};

pub mod format;

const POINTS: [AnchorPoint; 9] = [
    AnchorPoint::TopLeft,
    AnchorPoint::Top,
    AnchorPoint::TopRight,
    AnchorPoint::Left,
    AnchorPoint::Center,
    AnchorPoint::Right,
    AnchorPoint::BottomLeft,
    AnchorPoint::Bottom,
    AnchorPoint::BottomRight,
];

pub struct Placement {
    pub name: String,
    pub level: i32,
    pub point: AnchorPoint,
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
}

pub fn capture_frame(frame: &Frame, root: LayoutRect) -> Option<Placement> {
    let name = frame.name.as_ref().filter(|name| !name.is_empty())?;
    let can_move_or_resize = frame.movable || frame.resizable;
    let queryable = crate::widget::has_queryable_rect(frame, frame.id);
    let requested_persistence = frame.user_placed && !frame.dont_save_position;
    let eligible = requested_persistence && can_move_or_resize && queryable;
    if !eligible {
        return None;
    }
    let rect = frame.layout_rect?;
    let (point, x, y) = nearest_corresponding_point(rect, root);
    let scale = frame.effective_scale;
    Some(Placement {
        name: name.clone(),
        level: frame.frame_level,
        point,
        x: round_frame_units(x, scale),
        y: round_frame_units(y, scale),
        width: round_frame_units(rect.width, scale),
        height: round_frame_units(rect.height, scale),
    })
}

fn round_frame_units(value: f32, effective_scale: f32) -> i32 {
    (value / effective_scale).round_ties_even() as i32
}

fn nearest_corresponding_point(rect: LayoutRect, root: LayoutRect) -> (AnchorPoint, f32, f32) {
    let mut nearest = (POINTS[0], 0.0, 0.0);
    let mut minimum = f32::INFINITY;
    for point in POINTS {
        let (x, y) = corresponding_displacement(rect, root, point);
        let distance = x * x + y * y;
        if distance < minimum {
            minimum = distance;
            nearest = (point, x, y);
        }
    }
    nearest
}

fn corresponding_displacement(
    rect: LayoutRect,
    root: LayoutRect,
    point: AnchorPoint,
) -> (f32, f32) {
    let horizontal = point.horizontal_factor();
    let vertical = match point {
        AnchorPoint::TopLeft | AnchorPoint::Top | AnchorPoint::TopRight => 0.0,
        AnchorPoint::Left | AnchorPoint::Center | AnchorPoint::Right => 0.5,
        AnchorPoint::BottomLeft | AnchorPoint::Bottom | AnchorPoint::BottomRight => 1.0,
    };
    let x = rect.x - root.x + (rect.width - root.width) * horizontal;
    let y = root.y - rect.y + (root.height - rect.height) * vertical;
    (x, y)
}
