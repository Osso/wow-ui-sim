//! Left, Right, Home and End of a focused EditBox (docs/specs/editbox-arrow-pressed.md).

use super::{WowLuaEnv, unmodified_key_name};

impl WowLuaEnv {
    /// VERIFIED on Retail, Forever and Mists, INFERRED on the other clients (answer 639): the
    /// caret moves from its own place, not from an end of the selection. Without Shift the
    /// selection goes, also when the caret stays.
    pub(super) fn move_editbox_caret(&self, fid: u64, key: &str) {
        let mut sim = self.state.borrow_mut();
        let names = |modifier| key.split('-').any(|part| part == modifier);
        let shift = sim.modifier_keys.shift || names("SHIFT");
        let control = sim.modifier_keys.control || names("CTRL");
        let Some(frame) = sim.widgets.get_mut_visual(fid) else {
            return;
        };
        if !shift {
            frame.take_editbox_selection();
        }
        let letters: Vec<char> = frame.text.as_deref().unwrap_or_default().chars().collect();
        let caret = (frame.editbox_cursor_pos.max(0) as usize).min(letters.len());
        let (before, after) = letters.split_at(caret);
        let place = match (unmodified_key_name(key), control) {
            ("LEFT", false) => caret.saturating_sub(1),
            ("LEFT", true) => caret - letters_to_word(before.iter().rev()),
            ("RIGHT", false) => (caret + 1).min(letters.len()),
            ("RIGHT", true) => caret + letters_past_word(after),
            ("HOME", false) => line_break(before.iter().rev()).map_or(0, |count| caret - count),
            ("END", false) => line_break(after.iter()).map_or(letters.len(), |count| caret + count),
            ("HOME", true) => 0,
            ("END", true) => letters.len(),
            _ => caret,
        };
        if frame.editbox_cursor_pos != place as i32 {
            frame.editbox_cursor_pos = place as i32;
            frame.mark_editbox_cursor_changed();
        }
    }
}

/// The count of letters before the next line break. A soft wrap is none.
fn line_break<'a>(mut letters: impl Iterator<Item = &'a char>) -> Option<usize> {
    letters.position(|&letter| letter == '\n')
}

/// Backward to the start of a word. INFERRED: space divides words; the exact bounds are UNKNOWN.
fn letters_to_word<'a>(letters: impl Iterator<Item = &'a char> + Clone) -> usize {
    let spaces = letters.clone().take_while(|c| c.is_whitespace()).count();
    let word = letters.skip(spaces).take_while(|c| !c.is_whitespace());
    spaces + word.count()
}

/// Forward to the start of the next word, INFERRED as above.
fn letters_past_word(letters: &[char]) -> usize {
    let word = letters.iter().take_while(|c| !c.is_whitespace()).count();
    let spaces = letters[word..].iter().take_while(|c| c.is_whitespace());
    word + spaces.count()
}
