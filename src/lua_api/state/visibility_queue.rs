//! Queue of the OnShow and OnHide handlers (clean-room answers 475, Q7, and 476).
//!
//! A run takes the queue in batches: what a handler adds goes to the next batch.

use std::collections::VecDeque;

/// Batches of one run. The entries that wait after the last one are lost, without a message.
const BATCH_LIMIT: u8 = 12;

#[derive(Clone, Copy)]
pub(crate) struct VisibilityEntry {
    pub(crate) frame: u64,
    pub(crate) shown: bool,
}

#[derive(Default)]
pub(crate) struct VisibilityQueue {
    waiting: VecDeque<VisibilityEntry>,
    /// Entries of the present batch that did not run yet. They are the first of `waiting`.
    batch_left: usize,
    batches: u8,
    running: bool,
}

impl VisibilityQueue {
    /// Start a run. False: a run is active and will reach the new entries.
    pub(crate) fn start(&mut self) -> bool {
        !std::mem::replace(&mut self.running, true)
    }

    pub(crate) fn push(&mut self, entry: VisibilityEntry) {
        self.waiting.push_back(entry);
    }

    /// The next entry to run. `None` ends the run.
    pub(crate) fn advance(&mut self) -> Option<VisibilityEntry> {
        if self.batch_left == 0 {
            self.start_batch();
        }
        let entry = self.waiting.pop_front();
        if entry.is_some() {
            self.batch_left -= 1;
        } else {
            self.batches = 0;
            self.running = false;
        }
        entry
    }

    fn start_batch(&mut self) {
        if self.batches == BATCH_LIMIT {
            self.waiting.clear();
        }
        self.batches += 1;
        self.batch_left = self.waiting.len();
    }

    /// Drop the waiting entries of a frame that another frame replaces.
    pub(crate) fn forget(&mut self, frame: u64) {
        let batch = self.waiting.iter().take(self.batch_left);
        let dropped = batch.filter(|entry| entry.frame == frame).count();
        self.batch_left -= dropped;
        self.waiting.retain(|entry| entry.frame != frame);
    }
}
