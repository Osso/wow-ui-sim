//! Left, Right, Home and End of a focused EditBox (docs/specs/editbox-arrow-pressed.md).

use super::{WowLuaEnv, unmodified_key_name};
use sim_system::lua_api::key_dispatch::caret::letters_past_word;
use sim_system::lua_api::key_dispatch::caret::letters_to_word;
use sim_system::lua_api::key_dispatch::caret::line_break;

impl WowLuaEnv {
    /// VERIFIED on Retail, Forever and Mists, INFERRED on the other clients (answer 639): the
    /// caret moves from its own place, not from an end of the selection. Without Shift the
    /// selection goes, also when the caret stays. INFERRED: with Shift it extends to the caret.
    pub(super) fn move_editbox_caret(&self, fid: u64, key: &str) {
        let mut sim = self.state.borrow_mut();
        let names = |modifier| key.split('-').any(|part| part == modifier);
        let shift = sim.modifier_keys.shift || names("SHIFT");
        let control = sim.modifier_keys.control || names("CTRL");
        let Some(frame) = sim.widgets.get_mut_visual(fid) else {
            return;
        };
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
        frame.move_editbox_caret_to(place as i32, shift);
    }
}
