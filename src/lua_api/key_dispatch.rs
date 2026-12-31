//! Key press dispatch and EditBox text editing.
//!
//! The public entry point is `WowLuaEnv::send_key_press`. [`recipients`] sends
//! a press to the focused EditBox, the keyboard frames and the binding handler.

mod recipients;
mod wrath;

use std::ops::Range;

use crate::Result;
use crate::event::EventArg;
use crate::lua_api::frame::methods::text_attribute_event::set_frame_text_value;
use crate::lua_api::methods::{call_function_state, create_string, frame_ref};
use crate::lua_api::script_helpers::{get_dispatch_script, run_script_entry};
use crate::lua_api::sim_substates::{BindingChord, ModifierKeys};
use rilua::{LuaApiMut, Val};

use super::env::WowLuaEnv;
use recipients::KeyPress;

// ── Utilities ─────────────────────────────────────────────────────────────────

enum EditboxCursorTarget {
    Delta(i32),
    Home,
    End,
}

/// Return `true` for any Lua value that is truthy (not nil and not false).
fn is_truthy(val: Val) -> bool {
    !matches!(val, Val::Nil | Val::Bool(false))
}

fn editbox_byte_range(text: &str, range: Range<usize>) -> Range<usize> {
    let start = text
        .char_indices()
        .nth(range.start)
        .map_or(text.len(), |(i, _)| i);
    let end = text
        .char_indices()
        .nth(range.end)
        .map_or(text.len(), |(i, _)| i);
    start..end
}

fn accepted_editbox_insertion_range(
    frame: &crate::widget::Frame,
    text: &str,
) -> Option<Range<usize>> {
    let selection = frame.editbox_selection().unwrap_or_else(|| {
        let cursor = frame.editbox_cursor_pos.max(0) as usize;
        cursor..cursor
    });
    let current = frame.text.as_deref().unwrap_or("");
    let range = editbox_byte_range(current, selection);
    let letters = current[..range.start].chars().count()
        + text.chars().count()
        + current[range.end..].chars().count();
    let bytes = current.len() - range.len() + text.len();
    let within_letters =
        frame.editbox_max_letters <= 0 || letters <= frame.editbox_max_letters as usize;
    let within_bytes = frame.editbox_max_bytes <= 0 || bytes <= frame.editbox_max_bytes as usize;
    (within_letters && within_bytes).then_some(range)
}

fn replace_editbox_byte_range(frame: &mut crate::widget::Frame, range: Range<usize>, text: &str) {
    let current = frame.text.get_or_insert_with(String::new);
    let cursor = current[..range.start].chars().count() + text.chars().count();
    current.replace_range(range, text);
    frame.editbox_cursor_pos = cursor as i32;
    refresh_editbox_render_text(frame);
}

fn editbox_deletion_range(
    frame: &mut crate::widget::Frame,
    before_cursor: bool,
) -> Option<Range<usize>> {
    if let Some(range) = frame.take_editbox_selection() {
        return Some(range);
    }
    let cursor = frame.editbox_cursor_pos.max(0) as usize;
    if before_cursor {
        cursor.checked_sub(1).map(|start| start..cursor)
    } else {
        let length = editbox_text_char_count(frame) as usize;
        (cursor < length).then_some(cursor..cursor + 1)
    }
}

fn refresh_editbox_render_text(frame: &mut crate::widget::Frame) {
    frame.text_stripped = frame.text.as_deref().map(crate::render::strip_wow_markup);
    frame.text_segments.clear();
}

fn editbox_text_char_count(frame: &crate::widget::Frame) -> i32 {
    frame
        .text
        .as_ref()
        .map(|text| text.chars().count() as i32)
        .unwrap_or(0)
}

fn printable_text_for_editbox_key<'a>(key: &'a str, text: Option<&'a str>) -> Option<String> {
    if let Some(text) = text {
        let printable: String = text.chars().filter(|c| !c.is_control()).collect();
        return (!printable.is_empty()).then_some(printable);
    }
    if key == "SPACE" {
        return Some(" ".to_string());
    }
    if key.chars().count() == 1 {
        return Some(key.to_lowercase());
    }
    None
}

pub(crate) fn normalized_key_name(key: &str) -> String {
    if let Some(control_key) = crate::key_names::ascii_control_key_to_letter(key) {
        return format!("CTRL-{control_key}");
    }
    key.to_ascii_uppercase()
}

fn is_arrow_key(key: &str) -> bool {
    matches!(key, "LEFT" | "RIGHT" | "UP" | "DOWN")
}

fn unmodified_key_name(key: &str) -> &str {
    let mut key = key;
    while let Some(rest) = key
        .strip_prefix("CTRL-")
        .or_else(|| key.strip_prefix("ALT-"))
        .or_else(|| key.strip_prefix("SHIFT-"))
    {
        key = rest;
    }
    key
}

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
        let released = {
            let mut lua = self.lua.borrow_mut();
            super::globals::keybindings::dispatch_key_binding_release(&mut lua, key)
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
        super::globals::keybindings::dispatch_key_binding(&mut lua, chord)
    }

    /// VERIFIED on Retail, Forever and Mists, INFERRED on the other clients except Wrath (answer
    /// 624): Alt with Up or Down recalls history without the script, and Left and Right move the
    /// caret before the script. The script receives the direction without modifiers.
    fn dispatch_editbox_arrow(&self, fid: u64, arrow: &str) -> Result<()> {
        if crate::client_profile::ACTIVE == crate::client_profile::ClientProfile::Wrath {
            return self.dispatch_wrath_editbox_arrow(fid, arrow);
        }
        match arrow {
            "LEFT" => self.editbox_move_cursor(fid, -1)?,
            "RIGHT" => self.editbox_move_cursor(fid, 1)?,
            _ if self.alt_arrow_recalls_history(fid) => {
                return self.recall_editbox_history(fid, arrow == "UP");
            }
            _ => {}
        }
        let key_val = {
            let mut lua = self.lua.borrow_mut();
            create_string(lua.state_mut(), arrow)
        };
        self.fire_script_handler(fid, "OnArrowPressed", vec![key_val])
    }

    fn alt_arrow_recalls_history(&self, fid: u64) -> bool {
        let state = self.state.borrow();
        let single_line = |frame: &crate::widget::Frame| !frame.editbox_multi_line;
        state.modifier_keys.alt && state.widgets.get(fid).is_some_and(single_line)
    }

    /// Show the next stored line. A box that blocks Lua text recalls nothing (answer 624).
    fn recall_editbox_history(&self, fid: u64, backward: bool) -> Result<()> {
        let recalled = self
            .state
            .borrow_mut()
            .widgets
            .get_mut_visual(fid)
            .filter(|frame| !frame.editbox_rejects_lua_text())
            .and_then(|frame| frame.recall_editbox_history(backward));
        if let Some(text) = recalled {
            set_frame_text_value(self.rilua_mut().state_mut(), fid, Some(text), false)?;
        }
        Ok(())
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

    /// Move the cursor by `delta` characters (negative = left, positive = right).
    fn editbox_move_cursor(&self, fid: u64, delta: i32) -> Result<()> {
        self.set_editbox_cursor(fid, EditboxCursorTarget::Delta(delta))
    }

    fn set_editbox_cursor(&self, fid: u64, target: EditboxCursorTarget) -> Result<()> {
        let mut state = self.state.borrow_mut();
        if let Some(frame) = state.widgets.get_mut(fid) {
            let char_count = editbox_text_char_count(frame);
            let cursor = match target {
                EditboxCursorTarget::Delta(delta) => {
                    (frame.editbox_cursor_pos + delta).clamp(0, char_count)
                }
                EditboxCursorTarget::Home => 0,
                EditboxCursorTarget::End => char_count,
            };
            if frame.editbox_cursor_pos != cursor {
                frame.editbox_cursor_pos = cursor;
                frame.mark_editbox_cursor_changed();
            }
        }
        Ok(())
    }

    /// Move the cursor to the start of text (Home key).
    fn editbox_cursor_home(&self, fid: u64) -> Result<()> {
        self.set_editbox_cursor(fid, EditboxCursorTarget::Home)
    }

    /// Move the cursor to the end of text (End key).
    fn editbox_cursor_end(&self, fid: u64) -> Result<()> {
        self.set_editbox_cursor(fid, EditboxCursorTarget::End)
    }
}
