//! Pure hierarchy helpers shared by the rilua frame method modules.

use crate::widget::{Frame, FrameStrata, WidgetRegistry};

/// A proposed parent creates a cycle when its ancestry already contains the child.
/// The existing hierarchy is assumed acyclic; this checks the new edge before mutation.
pub fn would_create_parent_cycle(
    widgets: &WidgetRegistry,
    child_id: u64,
    new_parent_id: Option<u64>,
) -> bool {
    let mut ancestor_id = new_parent_id;
    while let Some(id) = ancestor_id {
        if id == child_id {
            return true;
        }
        ancestor_id = widgets.get(id).and_then(|frame| frame.parent_id);
    }
    false
}

pub fn reparent_widget(widgets: &mut WidgetRegistry, child_id: u64, new_parent_id: Option<u64>) {
    let old_parent_id = widgets.get(child_id).and_then(|frame| frame.parent_id);
    let same_parent = old_parent_id.is_some() && old_parent_id == new_parent_id;
    let was_visible = widgets.is_ancestor_visible(child_id);

    if !same_parent {
        // Before the move: the strata that lose the subtree rebuild too.
        widgets.mark_strata_dirty(widgets.drawn_strata_mask(child_id));
        detach_from_old_parent(widgets, child_id, old_parent_id);
    }

    let parent_props = read_parent_props(widgets, new_parent_id);
    update_child_parent_link(widgets, child_id, new_parent_id, same_parent, parent_props);
    if !same_parent {
        widgets.copy_window_movement_context(child_id, new_parent_id);
        recalculate_strata_level(widgets, child_id);
        widgets.inherit_raised(child_id, new_parent_id);
    }

    let parent_eff_alpha = parent_props.map(|(_, _, alpha, _)| alpha).unwrap_or(1.0);
    let parent_eff_scale = parent_props.map(|(_, _, _, scale)| scale).unwrap_or(1.0);
    widgets.propagate_effective_alpha(child_id, parent_eff_alpha);
    widgets.propagate_effective_scale(child_id, parent_eff_scale);

    if !same_parent {
        attach_to_new_parent(widgets, child_id, new_parent_id);
        widgets.note_attached(child_id, was_visible);
        widgets.wake_deferred_roots_in_subtree(child_id);
        // The mask of SetMask belongs to its texture: scrolling and layout of the old parent must
        // not act on it.
        if let Some(mask) = widgets.get(child_id).and_then(|texture| texture.own_mask) {
            reparent_widget(widgets, mask, new_parent_id);
        }
    }
}

fn detach_from_old_parent(widgets: &mut WidgetRegistry, child_id: u64, old_parent_id: Option<u64>) {
    if let Some(old_pid) = old_parent_id {
        let detached_button_text = detached_text_from_button(widgets, child_id, old_pid);
        if let Some(old_parent) = widgets.get_mut_visual(old_pid) {
            old_parent.children.retain(|&id| id != child_id);
            old_parent
                .children_keys
                .retain(|_, value| *value != child_id);
            if detached_button_text {
                clear_button_text_fields(old_parent);
            }
        }
    }
    if let Some(child) = widgets.get_mut_visual(child_id) {
        child.parent_key = None;
        child.is_slot_texture = false;
    }
}

fn detached_text_from_button(widgets: &WidgetRegistry, child_id: u64, parent_id: u64) -> bool {
    let is_font_string = widgets
        .get(child_id)
        .is_some_and(|child| child.widget_type == crate::widget::WidgetType::FontString);
    let parent = widgets.get(parent_id);
    is_font_string
        && parent.is_some_and(|p| {
            matches!(
                p.widget_type,
                crate::widget::WidgetType::Button | crate::widget::WidgetType::CheckButton
            ) && p.children_keys.get("Text") == Some(&child_id)
        })
}

fn clear_button_text_fields(button: &mut crate::widget::Frame) {
    button.text = None;
    button.text_stripped = None;
    button.text_segments.clear();
}

fn read_parent_props(
    widgets: &WidgetRegistry,
    new_parent_id: Option<u64>,
) -> Option<(FrameStrata, i32, f32, f32)> {
    new_parent_id.and_then(|pid| {
        widgets.get(pid).map(|parent| {
            (
                parent.frame_strata,
                parent.frame_level,
                parent.effective_alpha,
                parent.effective_scale,
            )
        })
    })
}

fn update_child_parent_link(
    widgets: &mut WidgetRegistry,
    child_id: u64,
    new_parent_id: Option<u64>,
    same_parent: bool,
    parent_props: Option<(FrameStrata, i32, f32, f32)>,
) {
    let Some(frame) = widgets.get_mut_visual(child_id) else {
        return;
    };
    frame.parent_id = new_parent_id;
    if same_parent {
        return;
    }
    if let Some((parent_strata, parent_level, _, _)) = parent_props {
        if !frame.has_fixed_frame_strata {
            frame.frame_strata = parent_strata;
        }
        frame.move_level(frame.level_under(parent_level));
    } else {
        frame.move_level(0);
    }
}

fn attach_to_new_parent(widgets: &mut WidgetRegistry, child_id: u64, new_parent_id: Option<u64>) {
    if let Some(new_pid) = new_parent_id
        && let Some(new_parent) = widgets.get_mut_visual(new_pid)
    {
        new_parent.children.push(child_id);
    }
}

pub fn propagate_strata_level_pub(widgets: &mut WidgetRegistry, root_id: u64, delta: i32) {
    propagate_strata_level(widgets, root_id, delta);
}

pub fn recalculate_strata_level_pub(widgets: &mut WidgetRegistry, root_id: u64) {
    recalculate_strata_level(widgets, root_id);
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

// A parent level of `None` stands for "below a fixed level": the strata still
// goes down, the levels stay.
fn recalculate_strata_level(widgets: &mut WidgetRegistry, root_id: u64) {
    let Some(root) = widgets.get(root_id) else {
        return;
    };
    let root_strata = root.frame_strata;
    let root_level = (!root.has_fixed_frame_level).then_some(root.frame_level);
    let mut queue: Vec<(u64, FrameStrata, Option<i32>)> = root
        .children
        .iter()
        .map(|&id| (id, root_strata, root_level))
        .collect();

    while let Some((child_id, parent_strata, parent_level)) = queue.pop() {
        let Some(child) = widgets.get_mut_visual(child_id) else {
            continue;
        };
        if !child.has_fixed_frame_strata {
            child.frame_strata = parent_strata;
        }
        let child_level = parent_level
            .map(|level| child.level_under(level))
            .filter(|&level| child.move_level(level));
        let child_strata = child.frame_strata;
        let children = child.children.iter();
        queue.extend(children.map(|&id| (id, child_strata, child_level)));
    }
}

#[cfg(test)]
mod tests {
    use super::reparent_widget;
    use crate::widget::{Frame, WidgetRegistry, WidgetType};

    #[test]
    fn reparent_widget_does_not_duplicate_same_parent_child() {
        let mut widgets = WidgetRegistry::new();
        let parent_id = register_frame(&mut widgets, "Parent", None);
        let child_id = register_frame(&mut widgets, "Child", Some(parent_id));

        widgets
            .get_mut_visual(parent_id)
            .expect("parent should exist")
            .children
            .push(child_id);

        reparent_widget(&mut widgets, child_id, Some(parent_id));

        let parent = widgets.get(parent_id).expect("parent should exist");
        assert_eq!(parent.children, vec![child_id]);
    }

    #[test]
    fn reparent_widget_moves_child_between_parent_lists() {
        let mut widgets = WidgetRegistry::new();
        let old_parent_id = register_frame(&mut widgets, "OldParent", None);
        let new_parent_id = register_frame(&mut widgets, "NewParent", None);
        let child_id = register_frame(&mut widgets, "Child", Some(old_parent_id));

        widgets
            .get_mut_visual(old_parent_id)
            .expect("old parent should exist")
            .children
            .push(child_id);

        reparent_widget(&mut widgets, child_id, Some(new_parent_id));

        assert!(
            widgets
                .get(old_parent_id)
                .expect("old parent should exist")
                .children
                .is_empty()
        );
        assert_eq!(
            widgets
                .get(new_parent_id)
                .expect("new parent should exist")
                .children,
            vec![child_id]
        );
    }

    fn register_frame(widgets: &mut WidgetRegistry, name: &str, parent_id: Option<u64>) -> u64 {
        let frame = Frame::new(WidgetType::Frame, Some(name.to_string()), parent_id);
        let id = frame.id;
        widgets.register(frame);
        id
    }
}
