//! The byte limits of FontString text (`docs/specs/fontstring-text-limits.md`).

use super::{Frame, WidgetType};
use crate::client_profile::{ACTIVE, ClientProfile};

/// `SetText` keeps a text of this size or less.
const SET_TEXT_LIMIT: usize = 30_000;
/// The bytes that `SetText` keeps of a longer text.
const SET_TEXT_KEPT: usize = 29_997;
/// The bytes that the format buffer of `SetFormattedText` holds.
const FORMATTED_TEXT_KEPT: usize = 4095;

impl Frame {
    /// The limits of Wrath are UNKNOWN.
    fn has_text_limits(&self) -> bool {
        self.widget_type == WidgetType::FontString && ACTIVE != ClientProfile::Wrath
    }

    /// Cut `text` as `SetText` does.
    pub(crate) fn limit_text(&self, text: &mut String) {
        if self.has_text_limits() && text.len() > SET_TEXT_LIMIT {
            cut(text, SET_TEXT_KEPT);
        }
    }

    /// Cut `text` as `SetFormattedText` does.
    pub(crate) fn limit_formatted_text(&self, text: &mut String) {
        if self.has_text_limits() {
            cut(text, FORMATTED_TEXT_KEPT);
        }
    }
}

/// Keep the first `kept` bytes. The client can cut a character in two; this storage
/// is UTF-8, so the cut is before that character.
fn cut(text: &mut String, kept: usize) {
    text.truncate(text.floor_char_boundary(kept));
}
