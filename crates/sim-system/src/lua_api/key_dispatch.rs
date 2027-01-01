//! Key press dispatch and EditBox text editing.
//!
//! The public entry point is `WowLuaEnv::send_key_press`. [`recipients`] sends
//! a press to the focused EditBox, the keyboard frames and the binding handler.

pub mod arrows;
pub mod caret;
pub mod recipients;

use rilua::Val;
use std::ops::Range;

// ── Utilities ─────────────────────────────────────────────────────────────────

/// Return `true` for any Lua value that is truthy (not nil and not false).
pub fn is_truthy(val: Val) -> bool {
    !matches!(val, Val::Nil | Val::Bool(false))
}

pub fn editbox_byte_range(text: &str, range: Range<usize>) -> Range<usize> {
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

pub fn accepted_editbox_insertion_range(
    frame: &crate::widget::Frame,
    text: &str,
) -> Option<Range<usize>> {
    let selection = frame.editbox_selection().unwrap_or_else(|| {
        let cursor = frame.editbox_cursor_pos.max(0) as usize;
        cursor..cursor
    });
    let current = frame.text.as_deref().unwrap_or("");
    let range = editbox_byte_range(current, selection);
    let fits = frame.fitting_editbox_insertion(&range, text).len() == text.len();
    fits.then_some(range)
}

pub fn replace_editbox_byte_range(
    frame: &mut crate::widget::Frame,
    range: Range<usize>,
    text: &str,
) {
    let current = frame.text.get_or_insert_with(String::new);
    let cursor = current[..range.start].chars().count() + text.chars().count();
    current.replace_range(range, text);
    frame.editbox_cursor_pos = cursor as i32;
    refresh_editbox_render_text(frame);
}

pub fn editbox_deletion_range(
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

pub fn printable_text_for_editbox_key<'a>(key: &'a str, text: Option<&'a str>) -> Option<String> {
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

pub fn normalized_key_name(key: &str) -> String {
    if let Some(control_key) = crate::key_names::ascii_control_key_to_letter(key) {
        return format!("CTRL-{control_key}");
    }
    key.to_ascii_uppercase()
}

pub fn is_arrow_key(key: &str) -> bool {
    matches!(key, "LEFT" | "RIGHT" | "UP" | "DOWN")
}

pub fn unmodified_key_name(key: &str) -> &str {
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
