use crate::widget::WidgetRegistry;

pub fn frame_has_layout_anchor(
    registry: &WidgetRegistry,
    frame: &crate::widget::Frame,
    id: u64,
) -> bool {
    !frame.anchors.is_empty()
        || is_root_screen_frame(frame, id)
        || is_layout_owned_child(registry, frame)
        || super::resolved_slider_thumb_rect(registry, frame).is_some()
        || super::line_anchor_targets(frame).is_some()
}

pub fn frame_has_render_layout(registry: &WidgetRegistry, id: u64) -> bool {
    let mut current_id = id;
    for _ in 0..64 {
        let Some(frame) = registry.get(current_id) else {
            return false;
        };
        if !frame_has_layout_anchor(registry, frame, current_id) {
            return false;
        }
        let Some(parent_id) = frame.parent_id else {
            return true;
        };
        current_id = parent_id;
    }
    false
}

fn is_root_screen_frame(frame: &crate::widget::Frame, id: u64) -> bool {
    (frame.parent_id.is_none() && id == 1) || frame.name.as_deref() == Some("UIParent")
}

fn is_layout_owned_child(registry: &WidgetRegistry, frame: &crate::widget::Frame) -> bool {
    let Some(parent_id) = frame.parent_id else {
        return false;
    };
    let Some(parent) = registry.get(parent_id) else {
        return false;
    };
    parent.statusbar_bar_id == Some(frame.id) || parent.scroll_child_id == Some(frame.id)
}
