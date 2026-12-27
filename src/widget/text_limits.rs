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

    /// Store the limit of XML `bytes`; 0 is no limit. True when the new limit gives the
    /// FontString an empty text buffer.
    pub(crate) fn set_text_byte_limit(&mut self, limit: u32) -> bool {
        let empties = self.has_text_limits() && limit != 0 && limit != self.text_byte_limit;
        self.text_byte_limit = limit;
        empties
    }

    /// Cut `text` as `SetText` does.
    pub(crate) fn limit_text(&self, text: &mut String) {
        if self.has_text_limits() && text.len() > SET_TEXT_LIMIT {
            cut(text, SET_TEXT_KEPT);
        }
        self.limit_text_bytes(text);
    }

    /// Cut `text` as `SetFormattedText` does.
    pub(crate) fn limit_formatted_text(&self, text: &mut String) {
        if self.has_text_limits() {
            cut(text, FORMATTED_TEXT_KEPT);
        }
        self.limit_text_bytes(text);
    }

    /// The limit counts the end byte of the text, so it keeps one byte less.
    fn limit_text_bytes(&self, text: &mut String) {
        if self.has_text_limits() && self.text_byte_limit != 0 {
            cut(text, self.text_byte_limit as usize - 1);
        }
    }
}

/// Keep the first `kept` bytes. The client can cut a character in two; this storage
/// is UTF-8, so the cut is before that character.
fn cut(text: &mut String, kept: usize) {
    text.truncate(text.floor_char_boundary(kept));
}
