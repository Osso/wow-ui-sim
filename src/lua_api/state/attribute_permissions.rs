//! Wrath `Frame:AllowAttributeChanges` grants.
//!
//! INFERRED (native behavior is UNKNOWN, clean-room 103): a grant covers one
//! frame and ends when the outermost running script that made it returns.

use std::collections::HashSet;

#[derive(Default)]
pub(crate) struct AttributePermissions {
    running_scripts: u32,
    frames: HashSet<u64>,
}

impl AttributePermissions {
    pub(crate) fn enter_script(&mut self) {
        self.running_scripts += 1;
    }

    pub(crate) fn leave_script(&mut self) {
        self.running_scripts -= 1;
        if self.running_scripts == 0 {
            self.frames.clear();
        }
    }

    /// A grant outside every script has nothing to end it, so it is dropped.
    pub(crate) fn grant(&mut self, frame_id: u64) {
        if self.running_scripts > 0 {
            self.frames.insert(frame_id);
        }
    }

    pub(crate) fn allows(&self, frame_id: u64) -> bool {
        self.frames.contains(&frame_id)
    }
}
