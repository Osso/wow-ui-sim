//! The state of a button and the shown flags of its texture slots.

use super::SimState;
use crate::widget::{AttributeValue, ButtonState, frame_is_button};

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
        }
    }

    /// Show or hide the checked textures as the checked value and the enabled state want it.
    pub(crate) fn apply_checked_textures(&mut self, id: u64) {
        for key in ["CheckedTexture", "DisabledCheckedTexture"] {
            if let Some(texture) = self.widgets.button_slot(id, key) {
                let shown = self.widgets.new_slot_texture_is_shown(id, key);
                self.set_frame_visible(texture, shown);
            }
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
