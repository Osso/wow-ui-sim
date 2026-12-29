use super::SimState;
use crate::widget::{Frame, next_region_order};

impl SimState {
    /// Schedule one frame for incremental hit-grid repair after input
    /// eligibility changes without changing layout or visibility.
    pub fn queue_hit_grid_eligibility_change(&mut self, id: u64) {
        self.pending_hit_grid_changes.push((id, true));
    }

    /// Change an input flag of frame `id` and repair the hit grid if the frame
    /// enters or leaves it.
    pub fn change_hit_grid_input(&mut self, id: u64, apply: impl FnOnce(&mut Frame)) {
        let Some(frame) = self.widgets.get_mut(id) else {
            return;
        };
        let was_eligible = frame.has_hit_grid_input();
        apply(frame);
        if was_eligible != frame.has_hit_grid_input() {
            if !was_eligible {
                frame.mouse_entry = next_region_order();
                self.refresh_subtree_in_buckets(id);
            }
            self.queue_hit_grid_eligibility_change(id);
        }
    }
}
