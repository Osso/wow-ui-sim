//! Physical history slots of an EditBox: a ring of a set capacity (reconstructed from Wrath,
//! INFERRED on the other clients).

use super::Frame;

impl Frame {
    pub(crate) fn resize_editbox_history(&mut self, capacity: usize) {
        self.editbox_history.resize(capacity, None);
        self.editbox_history_cursor = self.editbox_history_cursor.min(capacity.saturating_sub(1));
        self.editbox_history_max = capacity as i32;
    }

    pub(crate) fn append_editbox_history(&mut self, text: String) {
        let capacity = self.editbox_history_max as usize;
        if capacity == 0 {
            return;
        }
        let cursor = self.editbox_history_cursor;
        self.editbox_history[cursor] = Some(text);
        self.editbox_history_cursor = (cursor + 1) % capacity;
    }

    pub(crate) fn clear_editbox_history(&mut self) {
        self.editbox_history.fill(None);
        self.editbox_history_cursor = 0;
    }

    pub(crate) fn recall_editbox_history(&mut self, backward: bool) -> Option<String> {
        let capacity = self.editbox_history_max as usize;
        if capacity == 0 {
            return None;
        }
        let mut candidate = self.editbox_history_cursor;
        for _ in 0..capacity {
            candidate = if backward {
                (candidate + capacity - 1) % capacity
            } else {
                (candidate + 1) % capacity
            };
            if self.editbox_history[candidate].is_some() {
                self.editbox_history_cursor = candidate;
                return self.editbox_history[candidate].clone();
            }
        }
        None
    }
}
