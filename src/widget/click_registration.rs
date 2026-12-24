//! Which button edges a click fires on, for the mouse and for click bindings.

use super::{Frame, WidgetType};

/// Whether `frame` can be clicked at all.
pub fn frame_is_button(frame: &Frame) -> bool {
    matches!(
        frame.widget_type,
        WidgetType::Button | WidgetType::CheckButton
    )
}

/// Whether a mouse press (`down`) or release of `button_name` clicks `frame`.
/// Without `RegisterForClicks`, a button clicks on the release of LeftButton.
pub fn frame_click_registration_matches(frame: &Frame, button_name: &str, down: bool) -> bool {
    if frame.registered_click_buttons.is_empty() {
        return frame_is_button(frame) && !down && button_name == "LeftButton";
    }

    let edge = if down { "Down" } else { "Up" };
    let specific = format!("{button_name}{edge}");
    let any = format!("Any{edge}");
    frame.registered_click_buttons.iter().any(|registered| {
        registered.eq_ignore_ascii_case(&specific) || registered.eq_ignore_ascii_case(&any)
    })
}

/// Whether the press (`down`) or release of a binding key clicks `frame`. A
/// registration of any mouse button for that edge counts, not only one for the
/// button that the binding names.
pub fn frame_key_click_registration_matches(frame: &Frame, down: bool) -> bool {
    if frame.registered_click_buttons.is_empty() {
        return frame_is_button(frame) && !down;
    }
    let edge = if down { "down" } else { "up" };
    frame
        .registered_click_buttons
        .iter()
        .any(|registered| registered.to_ascii_lowercase().ends_with(edge))
}
