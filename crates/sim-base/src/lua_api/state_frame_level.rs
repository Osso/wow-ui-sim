//! Frame-level changes requested by scripts and XML.

use super::SimState;
use super::frame::propagate_strata_level_pub;
use crate::widget::WidgetRegistry;

impl SimState {
    /// `SetFrameLevel`: a frame that uses the level of its parent keeps that
    /// level, whatever level the caller asks for.
    pub fn request_frame_level(&mut self, id: u64, requested: i32) {
        let Some(frame) = self.widgets.get(id) else {
            return;
        };
        let uses_parent_level = frame.uses_parent_level;
        let level = parent_frame_level(&self.widgets, id)
            .filter(|_| uses_parent_level)
            .unwrap_or(requested);
        self.change_frame_level(id, level);
    }

    /// `SetUsingParentLevel` and the XML attribute `useParentLevel`: the frame
    /// gets the level of its parent, or the level above it when `using` is
    /// false. A fixed level stays; the flag is stored.
    pub fn set_frame_using_parent_level(&mut self, id: u64, using: bool) {
        let Some(frame) = self.widgets.get_mut_visual(id) else {
            return;
        };
        frame.uses_parent_level = using;
        if let Some(parent_level) = parent_frame_level(&self.widgets, id) {
            self.change_frame_level(id, parent_level + i32::from(!using));
        }
    }

    /// `SetFixedFrameLevel` and the XML attribute `fixedFrameLevel`: only the
    /// flag changes.
    pub fn set_frame_level_fixed(&mut self, id: u64, fixed: bool) {
        if let Some(frame) = self.widgets.get_mut_visual(id) {
            frame.has_fixed_frame_level = fixed;
        }
    }

    fn change_frame_level(&mut self, id: u64, level: i32) {
        let Some(current) = self.widgets.get(id).map(|frame| frame.frame_level) else {
            return;
        };
        if current == level {
            return;
        }
        let moved = self
            .widgets
            .get_mut_visual(id)
            .is_some_and(|frame| frame.move_level(level));
        if !moved {
            return;
        }
        propagate_strata_level_pub(&mut self.widgets, id, level - current);
        self.invalidate_strata_buckets();
        // Frame level is part of the hit-grid render-order key; re-insert the
        // subtree at its new position.
        self.queue_hit_grid_eligibility_change(id);
    }
}

fn parent_frame_level(widgets: &WidgetRegistry, id: u64) -> Option<i32> {
    let parent_id = widgets.get(id)?.parent_id?;
    widgets.get(parent_id).map(|parent| parent.frame_level)
}
