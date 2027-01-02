use crate::widget::WidgetRegistry;

pub fn frame_has_layout_anchor(registry: &WidgetRegistry, frame: &crate::widget::Frame) -> bool {
    !frame.anchors.is_empty()
        || is_root_screen_frame(frame)
        || is_scroll_child(registry, frame)
        || super::resolved_slider_thumb_rect(registry, frame).is_some()
        || super::line_anchor_targets(frame).is_some()
}

/// UIParent and the WorldFrame fill the screen while they have no points.
pub(super) fn is_root_screen_frame(frame: &crate::widget::Frame) -> bool {
    frame.anchors.is_empty()
        && (frame.widget_type == crate::widget::WidgetType::WorldFrame || frame.is_ui_parent())
}

fn is_scroll_child(registry: &WidgetRegistry, frame: &crate::widget::Frame) -> bool {
    let Some(parent_id) = frame.parent_id else {
        return false;
    };
    let Some(parent) = registry.get(parent_id) else {
        return false;
    };
    parent.scroll_child_id == Some(frame.id)
}
