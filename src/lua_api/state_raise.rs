//! Raised value (clean-room answer 208, section 5).
//!
//! Every frame has one, and it sorts before the frame level. A raise writes a new
//! value into the nearest toplevel frame and its same-strata subtree. The level
//! does not change.

use super::state::SimState;

impl SimState {
    /// The raise operation: `Raise`, mouse down, `StartMoving`, `StartSizing`.
    /// Without a toplevel frame at or above `id`, nothing occurs.
    pub fn raise_frame(&mut self, id: u64) {
        let Some(target) = self.raise_target(id) else {
            return;
        };
        let held = self.widgets.get(target).map_or(0, |frame| frame.raised);
        if held != 0 && held == self.raise_counter {
            return;
        }
        self.raise_counter = self
            .raise_counter
            .checked_add(1)
            .expect("raise counter overflow");
        self.write_raised(target, self.raise_counter);
    }

    /// `Lower` writes zero where `Raise` writes the new value.
    pub fn lower_frame(&mut self, id: u64) {
        if let Some(target) = self.raise_target(id) {
            self.write_raised(target, 0);
        }
    }

    /// Show raises a toplevel frame only, not the window around another frame.
    pub(crate) fn raise_shown_toplevel(&mut self, id: u64) {
        if self.widgets.get(id).is_some_and(|frame| frame.toplevel) {
            self.raise_frame(id);
        }
    }

    /// `GetRaisedFrameLevel`: the value of the nearest toplevel frame.
    pub(crate) fn raised_frame_level(&self, id: u64) -> u64 {
        self.toplevel_ancestors(id)
            .next()
            .map_or(0, |frame| frame.raised)
    }

    fn raise_target(&self, id: u64) -> Option<u64> {
        self.toplevel_ancestors(id).next().map(|frame| frame.id)
    }

    fn write_raised(&mut self, target: u64, value: u64) {
        if self.widgets.spread_raised(target, value) {
            // The raised value is part of the draw and hit order. It changes keys
            // under `target` only, and no strata: the other ids keep their places.
            self.pending_hit_grid_changes.push((target, true));
            self.refresh_subtree_in_buckets(target);
        }
    }
}
