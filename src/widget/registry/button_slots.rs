//! State texture slots of buttons, which share `children_keys` with the parent keys.

use super::WidgetRegistry;
use crate::widget::{DrawLayer, Frame, WidgetType};

const BUTTON_SLOTS: [&str; 6] = [
    "NormalTexture",
    "PushedTexture",
    "HighlightTexture",
    "DisabledTexture",
    "CheckedTexture",
    "DisabledCheckedTexture",
];

/// The draw layer of a texture that enters a slot (clean-room answer 470, 1.3).
pub(crate) fn slot_draw_layer(key: &str) -> DrawLayer {
    match key {
        "HighlightTexture" => DrawLayer::Highlight,
        "CheckedTexture" | "DisabledCheckedTexture" => DrawLayer::Overlay,
        _ => DrawLayer::Artwork,
    }
}

/// The state of a button. Each state has a texture slot.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ButtonState {
    Normal,
    Pushed,
    Disabled,
}

impl ButtonState {
    pub fn of(button: &Frame) -> Self {
        if !button.is_enabled() {
            Self::Disabled
        } else if button.button_state == 1 {
            Self::Pushed
        } else {
            Self::Normal
        }
    }

    pub(crate) fn slot(self) -> &'static str {
        match self {
            Self::Normal => "NormalTexture",
            Self::Pushed => "PushedTexture",
            Self::Disabled => "DisabledTexture",
        }
    }
}

impl WidgetRegistry {
    /// The slot that a checked button shows: DisabledCheckedTexture when the button is disabled and
    /// has one, else CheckedTexture (clean-room answer 470, 3.5).
    fn checked_slot(&self, button: &Frame) -> &'static str {
        let disabled = "DisabledCheckedTexture";
        if !button.is_enabled() && self.button_slot(button.id, disabled).is_some() {
            disabled
        } else {
            "CheckedTexture"
        }
    }

    /// Whether a new texture in the slot `key` starts shown (clean-room answer 449, 7B.4; the
    /// slots other than NormalTexture are INFERRED).
    pub(crate) fn new_slot_texture_is_shown(&self, button_id: u64, key: &str) -> bool {
        let Some(button) = self.get(button_id) else {
            return true;
        };
        match key {
            "HighlightTexture" => true,
            "CheckedTexture" | "DisabledCheckedTexture" => {
                button.is_checked() && self.checked_slot(button) == key
            }
            _ => ButtonState::of(button).slot() == key,
        }
    }

    /// The texture object in the slot `key` of a button.
    pub(crate) fn button_slot(&self, button_id: u64, key: &str) -> Option<u64> {
        if !self.has_button_slot(button_id, key) {
            return None;
        }
        let texture_id = *self.get(button_id)?.children_keys.get(key)?;
        self.is_slot_texture(texture_id).then_some(texture_id)
    }

    /// Whether `key` names a slot that `child` must not take. A written key is a plain Lua field:
    /// it never moves a texture into another slot (clean-room answer 449, 6.6 and 7C.2).
    pub(crate) fn is_other_button_slot(&self, button_id: u64, key: &str, child_id: u64) -> bool {
        self.has_button_slot(button_id, key)
            && match self.button_slot(button_id, key) {
                Some(texture_id) => texture_id != child_id,
                None => self.is_slot_texture(child_id),
            }
    }

    /// Whether the object is the texture of a button slot: its `parent_key` is the slot name.
    pub(crate) fn is_button_slot_texture(&self, id: u64) -> bool {
        self.get(id).is_some_and(|child| {
            child
                .parent_id
                .zip(child.parent_key.as_deref())
                .is_some_and(|(button_id, key)| self.button_slot(button_id, key) == Some(id))
        })
    }

    fn has_button_slot(&self, id: u64, key: &str) -> bool {
        BUTTON_SLOTS.contains(&key)
            && self.get(id).is_some_and(|frame| {
                matches!(
                    frame.widget_type,
                    WidgetType::Button | WidgetType::CheckButton
                )
            })
    }

    fn is_slot_texture(&self, id: u64) -> bool {
        self.get(id).is_some_and(|child| child.is_slot_texture)
    }
}
