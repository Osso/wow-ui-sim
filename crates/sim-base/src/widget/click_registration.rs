//! Which button edges a click fires on, for the mouse and for click bindings.

use super::{Frame, WidgetType};

/// Whether `frame` can be clicked at all.
pub fn frame_is_button(frame: &Frame) -> bool {
    matches!(
        frame.widget_type,
        WidgetType::Button | WidgetType::CheckButton
    )
}
