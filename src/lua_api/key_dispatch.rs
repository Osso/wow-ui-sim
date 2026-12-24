//! Key press dispatch: Escape handling, OnKeyDown propagation, and EditBox text
//! editing.
//!
//! This is a rilua port of the master-era `key_dispatch.rs`. The public entry
//! point is `WowLuaEnv::send_key_press`.
//!
//! Architectural differences from master:
//! - rilua has no `Val::Int` — numeric values are `Val::Num(f64)`.
//! - rilua's `fire_script_handler` does not return values; a dedicated
//!   `fire_handler_returns_truthy` calls the handler directly and captures
//!   the return.
//! - Keybinding dispatch is backed by `SimState.keybindings` (not registry
//!   tables), via `dispatch_key_binding` in the keybindings module.

mod wrath;

use std::ops::Range;

use crate::Result;
use crate::lua_api::methods::{call_function_state, create_string, frame_ref};
use crate::lua_api::script_helpers::{get_dispatch_script, run_script_entry};
use crate::lua_api::sim_substates::{ModifierKeys, PendingRelease};
use rilua::{LuaApiMut, Val};

use super::env::WowLuaEnv;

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
        self.with_host_input_operation(|| {
            let result = self.send_key_down(key, text);
            self.send_key_up(key);
            result
        })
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
        self.with_host_input_operation(|| {
            super::editbox_update::flush(self)?;
            let normalized = normalized_key_name(key);
            let key = normalized.as_str();
            let name = unmodified_key_name(key);
            self.state
                .borrow_mut()
                .pressed_keys
                .insert(name.to_string());
            // SHIFT, CTRL and ALT change nothing for these in a focused EditBox.
            if matches!(name, "ENTER" | "ESCAPE" | "TAB") && self.focused_editbox().is_some() {
                self.with_named_modifiers(key, || self.route_key(name, text, repeat))
            } else {
                self.route_key(key, text, repeat)
            }
        })
    }

    fn route_key(&self, key: &str, text: Option<&str>, repeat: bool) -> Result<()> {
        if key == "ESCAPE" {
            self.dispatch_escape(repeat)
        } else {
            self.dispatch_key(key, text, repeat)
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

    /// Release a physical key without dispatching another key-down event.
    pub fn send_key_up(&self, key: &str) {
        let normalized = normalized_key_name(key);
        let key = unmodified_key_name(&normalized);
        let was_pressed = self.state.borrow_mut().pressed_keys.remove(key);
        if was_pressed {
            let mut lua = self.lua.borrow_mut();
            if let Err(error) =
                super::globals::keybindings::dispatch_key_binding_release(&mut lua, key)
            {
                super::script_helpers::call_error_handler_state(
                    lua.state_mut(),
                    &error.to_string(),
                );
            }
        }
    }

    // ── Escape ────────────────────────────────────────────────────────────────

    /// A focused EditBox takes Escape, whatever `OnEscapePressed` returns or
    /// does with the focus. Without one the ESCAPE binding runs.
    ///
    /// The default ESCAPE binding runs Blizzard's `ToggleGameMenu()`, whose
    /// retail ordering closes Settings, static popups, menus, spell targeting,
    /// and the game menu itself. Duplicating that close stack here causes drift.
    fn dispatch_escape(&self, repeat: bool) -> Result<()> {
        if !repeat {
            self.hold_focused_editbox_release("ESCAPE");
        }
        if let Some(fid) = self.focused_editbox() {
            self.fire_handler_returns_truthy(fid, "OnEscapePressed")?;
        } else if !repeat {
            self.run_key_binding("ESCAPE")?;
        }
        Ok(())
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

    /// The release of `key` goes to the EditBox that has the focus now, also
    /// after it loses the focus.
    fn hold_focused_editbox_release(&self, key: &str) {
        let Some(editbox) = self.focused_editbox() else {
            return;
        };
        self.state
            .borrow_mut()
            .keybindings
            .pending_releases
            .insert(key.to_string(), PendingRelease::EditBox(editbox));
    }

    /// Run the binding of `key`; `false` when the key has none that handles it.
    fn run_key_binding(&self, key: &str) -> Result<bool> {
        let mut lua = self.lua.borrow_mut();
        super::globals::keybindings::dispatch_key_binding(&mut lua, key, unmodified_key_name(key))
    }

    // ── General key dispatch ──────────────────────────────────────────────────

    /// Dispatch a non-Escape key: special EditBox handlers → keybinding →
    /// OnKeyDown propagation → EditBox text input.
    fn dispatch_key(&self, key: &str, text: Option<&str>, repeat: bool) -> Result<()> {
        let focused = self.state.borrow().focused_frame_id;
        if !repeat && matches!(key, "ENTER" | "TAB") {
            self.hold_focused_editbox_release(key);
        }
        if self.editbox_handler_consumes(focused, key)? {
            return Ok(());
        }
        self.insert_unhandled_newline(focused, key)?;

        let editbox_input = self.focused_editbox_accepts_key(focused, key);
        if !editbox_input && !repeat && self.run_key_binding(key)? {
            return Ok(());
        }

        self.dispatch_on_key_down(key, focused.filter(|_| editbox_input))?;

        if let Some(fid) = focused.filter(|_| editbox_input) {
            self.dispatch_editbox_key(fid, key, text)?;
        }

        Ok(())
    }

    /// Run the focused frame's handler for this key; a truthy return consumes it.
    fn editbox_handler_consumes(&self, focused: Option<u64>, key: &str) -> Result<bool> {
        let handler = match key {
            "ENTER" => "OnEnterPressed",
            "TAB" => "OnTabPressed",
            "SPACE" => "OnSpacePressed",
            _ => return Ok(false),
        };
        match focused {
            Some(fid) => self.fire_handler_returns_truthy(fid, handler),
            None => Ok(false),
        }
    }

    /// Enter in a multiline edit box without `OnEnterPressed` types a newline,
    /// before the key goes further.
    fn insert_unhandled_newline(&self, focused: Option<u64>, key: &str) -> Result<()> {
        let Some(fid) = focused.filter(|_| key == "ENTER") else {
            return Ok(());
        };
        let is_multiline = self
            .state
            .borrow()
            .widgets
            .get(fid)
            .is_some_and(|frame| frame.editbox_multi_line);
        let has_handler = || {
            let mut lua = self.lua.borrow_mut();
            get_dispatch_script(lua.state_mut(), fid, "OnEnterPressed").is_some()
        };
        if is_multiline && !has_handler() {
            self.editbox_insert_text(fid, "\n")?;
        }
        Ok(())
    }

    /// Alt-arrow mode leaves unmodified arrows available to keybindings.
    fn focused_editbox_accepts_key(&self, focused: Option<u64>, key: &str) -> bool {
        let Some(fid) = focused else {
            return false;
        };
        let state = self.state.borrow();
        let Some(frame) = state.widgets.get(fid) else {
            return false;
        };
        if frame.widget_type != crate::widget::WidgetType::EditBox {
            return false;
        }
        let requires_alt =
            is_arrow_key(unmodified_key_name(key)) && frame.editbox_alt_arrow_key_mode;
        if !requires_alt {
            return true;
        }
        state.modifier_keys.alt || key.split('-').any(|modifier| modifier == "ALT")
    }

    /// Dispatch a key event to a focused EditBox.
    fn dispatch_editbox_key(&self, fid: u64, key: &str, text: Option<&str>) -> Result<()> {
        let arrow = unmodified_key_name(key);
        if is_arrow_key(arrow) {
            return self.dispatch_editbox_arrow(fid, arrow);
        }
        match key {
            "BACKSPACE" => self.editbox_delete_text(fid, true)?,
            "DELETE" => self.editbox_delete_text(fid, false)?,
            "HOME" => self.editbox_cursor_home(fid)?,
            "END" => self.editbox_cursor_end(fid)?,
            _ => {
                if let Some(printable) = printable_text_for_editbox_key(key, text) {
                    self.editbox_insert_text(fid, &printable)?;
                }
            }
        }
        Ok(())
    }

    /// Arrow scripts receive the direction, not the modifier-prefixed binding key.
    fn dispatch_editbox_arrow(&self, fid: u64, arrow: &str) -> Result<()> {
        if crate::client_profile::ACTIVE == crate::client_profile::ClientProfile::Wrath {
            return self.dispatch_wrath_editbox_arrow(fid, arrow);
        }
        let key_val = {
            let mut lua = self.lua.borrow_mut();
            create_string(lua.state_mut(), arrow)
        };
        self.fire_script_handler(fid, "OnArrowPressed", vec![key_val])?;
        match arrow {
            "LEFT" => self.editbox_move_cursor(fid, -1),
            "RIGHT" => self.editbox_move_cursor(fid, 1),
            _ => Ok(()),
        }
    }

    // ── OnKeyDown propagation ─────────────────────────────────────────────────

    /// Fire OnKeyDown starting from the EditBox that takes the key, else from the
    /// focused frame or the first keyboard-enabled visible frame.
    fn dispatch_on_key_down(&self, key: &str, editbox: Option<u64>) -> Result<()> {
        let start_id = {
            let state = self.state.borrow();
            editbox.or(state.focused_frame_id).or_else(|| {
                state.widgets.iter_ids().find(|&id| {
                    state
                        .widgets
                        .get(id)
                        .map(|f| f.keyboard_enabled && f.visible)
                        .unwrap_or(false)
                })
            })
        };
        let Some(frame_id) = start_id else {
            return Ok(());
        };
        self.fire_on_key_down(frame_id, key)
    }

    /// Fire OnKeyDown, then follow the effective propagation policy up the parent chain.
    fn fire_on_key_down(&self, frame_id: u64, key: &str) -> Result<()> {
        let key_val = {
            let mut lua = self.lua.borrow_mut();
            create_string(lua.state_mut(), key)
        };
        self.fire_script_handler(frame_id, "OnKeyDown", vec![key_val])?;
        let propagate = {
            let mut lua = self.lua.borrow_mut();
            super::frame::methods::forbidden_aspects::read_keyboard_input_propagation(
                lua.state_mut(),
                frame_id,
            )?
        };
        if propagate {
            let parent = self
                .state
                .borrow()
                .widgets
                .get(frame_id)
                .and_then(|f| f.parent_id);
            if let Some(pid) = parent {
                return self.fire_on_key_down(pid, key);
            }
        }
        Ok(())
    }

    // ── Handler-returns-truthy ────────────────────────────────────────────────

    /// Fire a script handler and return whether it returned a truthy value.
    /// Uses a direct call (not through `call_widget_handler`) to capture
    /// the return value.
    pub(crate) fn fire_handler_returns_truthy(
        &self,
        widget_id: u64,
        handler_name: &str,
    ) -> Result<bool> {
        let mut lua = self.lua.borrow_mut();
        let handler = get_dispatch_script(lua.state_mut(), widget_id, handler_name);
        let Some(handler) = handler else {
            return Ok(false);
        };
        let frame_arg = frame_ref(lua.state_mut(), widget_id)?;
        let result = run_script_entry(lua.state_mut(), &handler, |state, handler| {
            call_function_state(state, handler, &[frame_arg])
        })?;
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
            frame.editbox_cursor_pos = match target {
                EditboxCursorTarget::Delta(delta) => {
                    (frame.editbox_cursor_pos + delta).clamp(0, char_count)
                }
                EditboxCursorTarget::Home => 0,
                EditboxCursorTarget::End => char_count,
            };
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
