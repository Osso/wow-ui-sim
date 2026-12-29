//! State texture slots of buttons, which share `children_keys` with the parent keys.

use super::WidgetRegistry;
use crate::widget::WidgetType;

const BUTTON_SLOTS: [&str; 6] = [
    "NormalTexture",
    "PushedTexture",
    "HighlightTexture",
    "DisabledTexture",
    "CheckedTexture",
    "DisabledCheckedTexture",
];

impl WidgetRegistry {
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
