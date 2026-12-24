//! Which button edges a click fires on, for the mouse and for click bindings.

use super::{Frame, WidgetType};

/// Whether a press (`down`) or release of `button_name` clicks `frame`.
/// Without `RegisterForClicks`, a button clicks on the release of LeftButton.
pub fn frame_click_registration_matches(frame: &Frame, button_name: &str, down: bool) -> bool {
    if frame.registered_click_buttons.is_empty() {
        return matches!(
            frame.widget_type,
            WidgetType::Button | WidgetType::CheckButton
        ) && !down
            && button_name == "LeftButton";
    }

    let edge = if down { "Down" } else { "Up" };
    let specific = format!("{button_name}{edge}");
    let any = format!("Any{edge}");
    frame.registered_click_buttons.iter().any(|registered| {
        registered.eq_ignore_ascii_case(&specific) || registered.eq_ignore_ascii_case(&any)
    })
}
