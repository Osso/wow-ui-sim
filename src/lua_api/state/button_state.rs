//! The state of a button and the shown flags of its texture slots.

use super::SimState;
use crate::widget::{AttributeValue, ButtonState, Frame, WidgetType, frame_is_button};

impl SimState {
    /// Change the state of a button. The texture of the old state is hidden only if the new state
    /// has a texture or is Normal; the texture of the new state is shown (clean-room answer 470,
    /// 3.3). The same state changes nothing. Returns whether the state changed.
    pub(crate) fn change_button_state(&mut self, id: u64, new: ButtonState) -> bool {
        let Some(old) = self.widgets.get(id).map(ButtonState::of) else {
            return false;
        };
        if old == new {
            return false;
        }
        self.store_button_state(id, old, new);
        let new_texture = self.widgets.button_slot(id, new.slot());
        if (new == ButtonState::Normal || new_texture.is_some())
            && let Some(old_texture) = self.widgets.button_slot(id, old.slot())
        {
            self.set_frame_visible(old_texture, false);
        }
        if let Some(texture) = new_texture {
            self.set_frame_visible(texture, true);
        }
        true
    }

    fn store_button_state(&mut self, id: u64, old: ButtonState, new: ButtonState) {
        let Some(button) = self.widgets.get_mut_visual(id) else {
            return;
        };
        button.button_state = u8::from(new == ButtonState::Pushed);
        if ButtonState::Disabled == old || ButtonState::Disabled == new {
            let enabled = AttributeValue::Boolean(new != ButtonState::Disabled);
            button.attributes.insert("__enabled".to_string(), enabled);
            // INFERRED: a new enabled value ends the lock of SetButtonState.
            button.button_state_locked = false;
        }
    }

    /// Set the checked value of a CheckButton. The present value changes nothing (answer 470, 3.6).
    pub fn set_button_checked(&mut self, id: u64, checked: bool) {
        if self.is_button_checked(id) == checked {
            return;
        }
        if let Some(button) = self.widgets.get_mut_visual(id) {
            let checked = AttributeValue::Boolean(checked);
            button.attributes.insert("__checked".to_string(), checked);
        }
        self.apply_checked_textures(id);
    }

    pub fn is_button_checked(&self, id: u64) -> bool {
        self.widgets.get(id).is_some_and(Frame::is_checked)
    }

    /// Show the texture of the checked value and hide the other one (answer 470, 3.5).
    pub(crate) fn apply_checked_textures(&mut self, id: u64) {
        if !self
            .widgets
            .get(id)
            .is_some_and(|button| button.widget_type == WidgetType::CheckButton)
        {
            return;
        }
        for key in ["CheckedTexture", "DisabledCheckedTexture"] {
            if let Some(texture) = self.widgets.button_slot(id, key) {
                let shown = self.widgets.new_slot_texture_is_shown(id, key);
                self.set_frame_visible(texture, shown);
            }
        }
    }

    /// Call before a texture enters the slot `key`. The first texture for the present state
    /// replaces the texture that the button shows without it, as a change to that state does
    /// (answer 470, 3.3 and 3.5; that a setter does it too is INFERRED).
    pub(crate) fn hide_texture_shown_for_empty_slot(&mut self, id: u64, key: &str) {
        let shown = match key {
            "DisabledCheckedTexture" => "CheckedTexture",
            "PushedTexture" | "DisabledTexture" => "NormalTexture",
            _ => return,
        };
        if self.widgets.button_slot(id, key).is_none()
            && self.widgets.new_slot_texture_is_shown(id, key)
            && let Some(texture) = self.widgets.button_slot(id, shown)
        {
            self.set_frame_visible(texture, false);
        }
    }

    /// A mouse press on a button follows the same rule (answer 470, 3.4: INFERRED).
    pub fn press_button(&mut self, id: u64) {
        self.change_button_state_by_mouse(id, ButtonState::Normal, ButtonState::Pushed);
    }

    pub fn release_button(&mut self, id: u64) {
        self.change_button_state_by_mouse(id, ButtonState::Pushed, ButtonState::Normal);
    }

    fn change_button_state_by_mouse(&mut self, id: u64, from: ButtonState, to: ButtonState) {
        let follows_mouse = self.widgets.get(id).is_some_and(|button| {
            frame_is_button(button)
                && !button.button_state_locked
                && ButtonState::of(button) == from
        });
        if follows_mouse {
            self.change_button_state(id, to);
        }
    }
}
