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
        let parent_level = parent_frame_level(&self.widgets, id);
        let level = parent_level
            .filter(|_| uses_parent_level)
            .unwrap_or(requested);
        if self.change_frame_level(id, level) && cfg!(feature = "client-wowforever") {
            keep_script_level_offset(&mut self.widgets, id, parent_level);
        }
    }

    /// `SetUsingParentLevel` and the XML attribute `useParentLevel`: the frame
    /// gets the level of its parent, or the level above it when `using` is
    /// false. A fixed level stays; the flag is stored.
    pub fn set_frame_using_parent_level(&mut self, id: u64, using: bool) {
        let Some(frame) = self.widgets.get_mut_visual(id) else {
            return;
        };
        frame.uses_parent_level = using;
        frame.frame_level_offset = None;
        if let Some(parent_level) = parent_frame_level(&self.widgets, id) {
            self.change_frame_level(id, parent_level + i32::from(!using));
        }
    }

    /// `SetFixedFrameLevel` and the XML attribute `fixedFrameLevel`: only the
    /// flag changes. After a release the next change starts from the current
    /// level, so a stored distance to the parent is measured again.
    pub fn set_frame_level_fixed(&mut self, id: u64, fixed: bool) {
        let parent_level = parent_frame_level(&self.widgets, id).unwrap_or(0);
        let Some(frame) = self.widgets.get_mut_visual(id) else {
            return;
        };
        let released = frame.has_fixed_frame_level && !fixed;
        frame.has_fixed_frame_level = fixed;
        if released && frame.frame_level_offset.is_some() {
            frame.frame_level_offset = Some(frame.frame_level - parent_level);
        }
    }

    fn change_frame_level(&mut self, id: u64, level: i32) -> bool {
        let Some(current) = self.widgets.get(id).map(|frame| frame.frame_level) else {
            return false;
        };
        if current == level {
            return false;
        }
        let moved = self
            .widgets
            .get_mut_visual(id)
            .is_some_and(|frame| frame.move_level(level));
        if !moved {
            return false;
        }
        propagate_strata_level_pub(&mut self.widgets, id, level - current);
        self.invalidate_strata_buckets();
        // Frame level is part of the hit-grid render-order key; re-insert the
        // subtree at its new position.
        self.queue_hit_grid_eligibility_change(id);
        true
    }
}

pub(crate) fn parent_frame_level(widgets: &WidgetRegistry, id: u64) -> Option<i32> {
    let parent_id = widgets.get(id)?.parent_id?;
    widgets.get(parent_id).map(|parent| parent.frame_level)
}

// Preserve an explicit script-selected relative level during later hierarchy
// recalculation. Delta propagation itself remains unchanged.
fn keep_script_level_offset(widgets: &mut WidgetRegistry, id: u64, parent_level: Option<i32>) {
    if let Some(frame) = widgets.get_mut_visual(id) {
        frame.frame_level_offset = parent_level.map(|parent| frame.frame_level - parent);
    }
}
