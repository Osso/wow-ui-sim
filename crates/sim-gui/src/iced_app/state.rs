//! State structs for the iced application.

use iced::{Point, mouse};

/// Inspector panel state for editing frame properties.
#[derive(Default, Clone)]
pub struct InspectorState {
    pub width: String,
    pub height: String,
    pub alpha: String,
    pub frame_level: String,
    pub visible: bool,
    pub mouse_enabled: bool,
}

/// Canvas-specific messages.
#[derive(Debug, Clone)]
pub enum CanvasMessage {
    MouseMove(Point),
    MouseLeave,
    MouseDown(Point),
    MouseUp(Point),
    MouseUpOutside,
    SecondaryMouseDown(SecondaryButton, Point),
    SecondaryMouseUp(SecondaryButton, Point),
    SecondaryMouseUpOutside(SecondaryButton),
}

/// A mouse button other than the left one, which also moves the focus and the sliders.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SecondaryButton {
    Right,
    Middle,
    Button4,
    Button5,
}

impl SecondaryButton {
    pub(super) const COUNT: usize = Self::ALL.len();
    pub(super) const ALL: [Self; 4] = [Self::Right, Self::Middle, Self::Button4, Self::Button5];

    pub(super) fn from_iced(button: mouse::Button) -> Option<Self> {
        match button {
            mouse::Button::Right => Some(Self::Right),
            mouse::Button::Middle => Some(Self::Middle),
            mouse::Button::Back => Some(Self::Button4),
            mouse::Button::Forward => Some(Self::Button5),
            mouse::Button::Left | mouse::Button::Other(_) => None,
        }
    }

    pub(super) fn to_iced(self) -> mouse::Button {
        match self {
            Self::Right => mouse::Button::Right,
            Self::Middle => mouse::Button::Middle,
            Self::Button4 => mouse::Button::Back,
            Self::Button5 => mouse::Button::Forward,
        }
    }

    /// The name that scripts get.
    pub(super) fn name(self) -> &'static str {
        match self {
            Self::Right => "RightButton",
            Self::Middle => "MiddleButton",
            Self::Button4 => "Button4",
            Self::Button5 => "Button5",
        }
    }

    /// The name in key bindings. The right button turns the camera and runs none.
    pub(super) fn binding_key(self) -> Option<&'static str> {
        match self {
            Self::Right => None,
            Self::Middle => Some("BUTTON3"),
            Self::Button4 => Some("BUTTON4"),
            Self::Button5 => Some("BUTTON5"),
        }
    }

    /// The slot in `App::pressed_links`. The left button has slot 0.
    pub(super) fn link_slot(self) -> usize {
        self as usize + 1
    }
}

impl CanvasMessage {
    pub(super) fn mouse_up_outside(button: mouse::Button) -> Option<Self> {
        match button {
            mouse::Button::Left => Some(Self::MouseUpOutside),
            _ => SecondaryButton::from_iced(button).map(Self::SecondaryMouseUpOutside),
        }
    }
}
