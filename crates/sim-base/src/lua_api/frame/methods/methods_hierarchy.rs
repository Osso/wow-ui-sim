//! Pure hierarchy helpers shared by the rilua frame method modules.

use crate::widget::Frame;
use crate::widget::WidgetRegistry;

pub fn propagate_strata_level_pub(widgets: &mut WidgetRegistry, root_id: u64, delta: i32) {
    propagate_strata_level(widgets, root_id, delta);
}

// Descendants of the same strata shift by the level delta of the parent. The
// update stops at a fixed level (clean room answer 393, a).
fn propagate_strata_level(widgets: &mut WidgetRegistry, root_id: u64, delta: i32) {
    let Some(root) = widgets.get(root_id) else {
        return;
    };
    let root_strata = root.frame_strata;
    let mut queue: Vec<_> = children_to_shift(root, delta).collect();
    while let Some((child_id, parent_level, delta)) = queue.pop() {
        let Some(child) = widgets.get_mut_visual(child_id) else {
            continue;
        };
        if child.frame_strata != root_strata {
            continue;
        }
        let previous = child.frame_level;
        let level = if child.uses_parent_level {
            parent_level
        } else {
            previous + delta
        };
        if child.move_level(level) {
            queue.extend(children_to_shift(child, level - previous));
        }
    }
}

/// Each child with the new level and the level change of its parent.
fn children_to_shift(parent: &Frame, delta: i32) -> impl Iterator<Item = (u64, i32, i32)> {
    let level = parent.frame_level;
    parent.children.iter().map(move |&id| (id, level, delta))
}
