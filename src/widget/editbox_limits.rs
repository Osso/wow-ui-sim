//! The letter and byte limits of EditBox text, see
//! docs/specs/editbox-text-position-selection.md.

use std::ops::Range;

use super::{Frame, WidgetType};
use crate::render::display_parts;

/// What counts against the limits of an EditBox.
#[derive(Clone, Copy, Default)]
struct TextUse {
    visible_letters: usize,
    invisible_letters: usize,
    visible_bytes: usize,
    invisible_bytes: usize,
}

impl TextUse {
    fn of(text: &str) -> Self {
        let mut total = Self::default();
        for (part, visible) in display_parts(text) {
            total.add(part, visible);
        }
        total
    }

    fn add(&mut self, part: &str, visible: bool) {
        let letters = part.chars().count();
        if visible {
            self.visible_letters += letters;
            self.visible_bytes += part.len();
        } else {
            self.invisible_letters += letters;
            self.invisible_bytes += part.len();
        }
    }
}

impl Frame {
    /// Cut a new EditBox text at its end, so that it fits the limits.
    pub(crate) fn limit_editbox_text(&self, text: &mut String) {
        text.truncate(self.fitting_editbox_bytes(TextUse::default(), text));
    }

    /// The part of `inserted` that fits when it replaces the bytes `range` of the text.
    pub(crate) fn fitting_editbox_insertion<'text>(
        &self,
        range: &Range<usize>,
        inserted: &'text str,
    ) -> &'text str {
        if !self.has_editbox_limits() {
            return inserted;
        }
        let mut rest = self.text.clone().unwrap_or_default();
        rest.replace_range(range.clone(), "");
        &inserted[..self.fitting_editbox_bytes(TextUse::of(&rest), inserted)]
    }

    /// The bytes of `text` that fit beside `used`. A code of the markup stays whole.
    fn fitting_editbox_bytes(&self, mut used: TextUse, text: &str) -> usize {
        if !self.has_editbox_limits() {
            return text.len();
        }
        let mut kept = 0;
        for (part, visible) in display_parts(text) {
            used.add(part, visible);
            if !self.editbox_accepts(used) {
                break;
            }
            kept += part.len();
        }
        kept
    }

    fn has_editbox_limits(&self) -> bool {
        let limits = [
            self.editbox_max_letters,
            self.editbox_max_bytes,
            self.editbox_visible_text_byte_limit,
            self.editbox_invisible_text_byte_limit,
        ];
        self.widget_type == WidgetType::EditBox && limits.iter().any(|&limit| limit > 0)
    }

    fn editbox_accepts(&self, used: TextUse) -> bool {
        let letters = if self.editbox_count_invisible_letters {
            used.visible_letters + used.invisible_letters
        } else {
            used.visible_letters
        };
        let bytes = used.visible_bytes + used.invisible_bytes;
        within(letters, self.editbox_max_letters)
            // The end byte of the text counts too.
            && within(bytes + 1, self.editbox_max_bytes)
            && within(used.visible_bytes, self.editbox_visible_text_byte_limit)
            && within(used.invisible_bytes, self.editbox_invisible_text_byte_limit)
    }
}

fn within(count: usize, limit: i32) -> bool {
    limit <= 0 || count <= limit as usize
}
