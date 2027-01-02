//! Key press dispatch and EditBox text editing.
//!
//! The public entry point is `WowLuaEnv::send_key_press`. [`recipients`] sends
//! a press to the focused EditBox, the keyboard frames and the binding handler.

use sim_system::lua_api::key_dispatch::accepted_editbox_insertion_range;
use sim_system::lua_api::key_dispatch::editbox_byte_range;
use sim_system::lua_api::key_dispatch::editbox_deletion_range;
use sim_system::lua_api::key_dispatch::is_arrow_key;
use sim_system::lua_api::key_dispatch::is_truthy;
pub(crate) use sim_system::lua_api::key_dispatch::normalized_key_name;
use sim_system::lua_api::key_dispatch::printable_text_for_editbox_key;
use sim_system::lua_api::key_dispatch::replace_editbox_byte_range;
use sim_system::lua_api::key_dispatch::unmodified_key_name;
mod arrows;
mod caret;
mod recipients;

use crate::Result;
use crate::event::EventArg;
use crate::lua_api::methods::{call_function_state, create_string, frame_ref};
use crate::lua_api::script_helpers::{get_dispatch_script, run_script_entry};
use crate::lua_api::sim_substates::{BindingChord, ModifierKeys};
use rilua::LuaApiMut;

use super::env::WowLuaEnv;
use recipients::KeyPress;

// ── WowLuaEnv impl ───────────────────────────────────────────────────────────

impl WowLuaEnv {
    /// Simulate a key press through WoW's full dispatch chain.
    ///
    /// `text` is the raw Unicode character(s) for typing into a focused
    /// EditBox. Pass `None` for non-printable keys.
    pub fn send_key_press(&self, key: &str, text: Option<&str>) -> Result<()> {
        let result = self.send_key_down(key, text);
        self.send_key_up(key);
        result
    }

    /// Dispatch a physical key-down while retaining its held state until key-up.
    pub fn send_key_down(&self, key: &str, text: Option<&str>) -> Result<()> {
        self.dispatch_held_key(key, text, false)
    }

    /// Dispatch an operating-system repeat of a held key. Scripts, text input
    /// and cursor movement run again; no key binding does.
    pub fn send_key_repeat(&self, key: &str, text: Option<&str>) -> Result<()> {
        self.dispatch_held_key(key, text, true)
    }

    /// `send_key_down` or, with `repeat`, `send_key_repeat`.
    pub fn dispatch_held_key(&self, key: &str, text: Option<&str>, repeat: bool) -> Result<()> {
        super::editbox_update::flush_focused(self)?;
        let normalized = normalized_key_name(key);
        let press = KeyPress {
            key: &normalized,
            text,
            repeat,
        };
        self.state
            .borrow_mut()
            .pressed_keys
            .insert(press.name().to_string());
        if !repeat {
            self.change_modifier(press.name())?;
        }
        if press.name() != press.key {
            self.with_named_modifiers(press.key, || self.route_key(&press))
        } else {
            self.route_key(&press)
        }
    }

    /// Run `dispatch` with the modifiers that `key` names held, for the
    /// handlers that ask `IsShiftKeyDown()`.
    fn with_named_modifiers(&self, key: &str, dispatch: impl FnOnce() -> Result<()>) -> Result<()> {
        let held = self.state.borrow().modifier_keys;
        let named = |modifier| key.split('-').any(|part| part == modifier);
        self.state.borrow_mut().modifier_keys = ModifierKeys {
            shift: held.shift || named("SHIFT"),
            control: held.control || named("CTRL"),
            alt: held.alt || named("ALT"),
            ..held
        };
        let result = dispatch();
        self.state.borrow_mut().modifier_keys = held;
        result
    }

    /// A modifier key changes its modifier before its press or release is
    /// dispatched, and signals `MODIFIER_STATE_CHANGED` (order INFERRED).
    fn change_modifier(&self, key: &str) -> Result<()> {
        let down = {
            let state = &mut *self.state.borrow_mut();
            if !state.modifier_keys.follow_key(key, &state.pressed_keys) {
                return Ok(());
            }
            state.pressed_keys.contains(key)
        };
        let args = [
            EventArg::String(key.to_string()),
            EventArg::Number(f64::from(u8::from(down))),
        ];
        let mut lua = self.lua.borrow_mut();
        super::client_events::signal(lua.state_mut(), "MODIFIER_STATE_CHANGED", &args)?;
        Ok(())
    }

    /// Release a physical key without dispatching another key-down event.
    pub fn send_key_up(&self, key: &str) {
        let normalized = normalized_key_name(key);
        let key = unmodified_key_name(&normalized);
        let was_pressed = self.state.borrow_mut().pressed_keys.remove(key);
        if !was_pressed {
            return;
        }
        self.report_key_error(self.change_modifier(key));
        self.release_binding_key(key);
    }

    /// Run the binding of a mouse button, such as `BUTTON3`, with the held modifiers. The
    /// caller has given the press to no frame; keyboard frames never get it. Returns
    /// whether the key has a binding.
    pub fn press_mouse_binding(&self, key: &str) -> bool {
        match self.run_key_binding(key) {
            Ok(has_run) => has_run,
            Err(error) => {
                self.report_key_error(Err(error));
                true
            }
        }
    }

    /// Run the binding of one wheel step: the press and at once the release.
    pub fn run_wheel_binding(&self, delta: f32) -> bool {
        let key = if delta > 0.0 {
            "MOUSEWHEELUP"
        } else {
            "MOUSEWHEELDOWN"
        };
        let has_run = self.press_mouse_binding(key);
        self.release_binding_key(key);
        has_run
    }

    /// End what the press of `key` started: a binding, or the `OnKeyUp` of a frame.
    pub fn release_binding_key(&self, key: &str) {
        let released = {
            let mut lua = self.lua.borrow_mut();
            self.with_input_scope(|| {
                super::globals::keybindings::dispatch_key_binding_release(&mut lua, key)
            })
        };
        self.report_key_error(released);
    }

    fn report_key_error(&self, result: Result<()>) {
        if let Err(error) = result {
            let mut lua = self.lua.borrow_mut();
            super::script_helpers::call_error_handler_state(lua.state_mut(), &error.to_string());
        }
    }

    /// The focused frame, if it is an EditBox.
    fn focused_editbox(&self) -> Option<u64> {
        let state = self.state.borrow();
        state.focused_frame_id.filter(|&id| {
            state
                .widgets
                .get(id)
                .is_some_and(|frame| frame.widget_type == crate::widget::WidgetType::EditBox)
        })
    }

    /// Run the binding of `key` with the modifiers that are held now; `false`
    /// when no chord of them has an action that can run.
    fn run_key_binding(&self, key: &str) -> Result<bool> {
        let chord = {
            let state = self.state.borrow();
            BindingChord::new(key, state.modifier_keys, &state.pressed_keys)
        };
        let mut lua = self.lua.borrow_mut();
        self.with_input_scope(|| super::globals::keybindings::dispatch_key_binding(&mut lua, chord))
    }

    // ── Handler-returns-truthy ────────────────────────────────────────────────

    /// Fire a script handler and return whether it returned a truthy value.
    /// Uses a direct call (not through `call_widget_handler`) to capture
    /// the return value.
    fn fire_handler_returns_truthy(&self, widget_id: u64, handler_name: &str) -> Result<bool> {
        let mut lua = self.lua.borrow_mut();
        let handler = get_dispatch_script(lua.state_mut(), widget_id, handler_name);
        let Some(handler) = handler else {
            return Ok(false);
        };
        let frame_arg = frame_ref(lua.state_mut(), widget_id)?;
        let result =
            run_script_entry(lua.state_mut(), &handler, &[frame_arg], call_function_state)?;
        Ok(is_truthy(result))
    }

    // ── EditBox text editing ──────────────────────────────────────────────────

    /// Insert accepted text, fire OnChar, and defer the changed notification.
    fn editbox_insert_text(&self, fid: u64, text: &str) -> Result<()> {
        let numeric = self
            .state
            .borrow()
            .widgets
            .get(fid)
            .map(|f| f.editbox_numeric)
            .unwrap_or(false);
        let is_valid_numeric = text
            .chars()
            .all(|c| c.is_ascii_digit() || c == '.' || c == '-');
        if numeric && !is_valid_numeric {
            return Ok(());
        }
        if !self.splice_text_at_cursor(fid, text) {
            return Ok(());
        }
        self.fire_char_events(fid, text)?;
        Ok(())
    }

    /// Write `text` into the frame's text buffer at the cursor position and
    /// advance the cursor by the number of characters inserted.
    fn splice_text_at_cursor(&self, fid: u64, text: &str) -> bool {
        let mut state = self.state.borrow_mut();
        let range = state
            .widgets
            .get(fid)
            .and_then(|frame| accepted_editbox_insertion_range(frame, text));
        let Some(range) = range else {
            return false;
        };
        let Some(frame) = state.widgets.get_mut_visual(fid) else {
            return false;
        };
        let _ = frame.take_editbox_selection();
        replace_editbox_byte_range(frame, range, text);
        frame.mark_editbox_text_changed(Some(true));
        true
    }

    /// Fire `OnChar` for each character in `text`.
    fn fire_char_events(&self, fid: u64, text: &str) -> Result<()> {
        for ch in text.chars() {
            let ch_str = ch.to_string();
            let char_val = {
                let mut lua = self.lua.borrow_mut();
                create_string(lua.state_mut(), &ch_str)
            };
            self.fire_script_handler(fid, "OnChar", vec![char_val])?;
        }
        Ok(())
    }

    /// Delete the selection, or one character on the requested side of the cursor.
    fn editbox_delete_text(&self, fid: u64, before_cursor: bool) -> Result<()> {
        {
            let mut state = self.state.borrow_mut();
            let Some(frame) = state.widgets.get_mut_visual(fid) else {
                return Ok(());
            };
            let Some(range) = editbox_deletion_range(frame, before_cursor) else {
                return Ok(());
            };
            let range = editbox_byte_range(frame.text.as_deref().unwrap_or(""), range);
            replace_editbox_byte_range(frame, range, "");
            frame.mark_editbox_text_changed(Some(true));
        }
        Ok(())
    }
}
