//! Pure hierarchy helpers shared by the rilua frame method modules.

use crate::widget::FrameStrata;
use crate::widget::WidgetRegistry;
use sim_base::lua_api::frame::methods::methods_hierarchy::propagate_strata_level_pub;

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
    let old_level = widgets.get(child_id).map_or(0, |frame| frame.frame_level);

    if !same_parent {
        // Before the move: the strata that lose the subtree rebuild too.
        widgets.mark_strata_dirty(widgets.drawn_strata_mask(child_id));
        detach_from_old_parent(widgets, child_id, old_parent_id);
    }

    let parent_props = read_parent_props(widgets, new_parent_id);
    update_child_parent_link(widgets, child_id, new_parent_id, same_parent, parent_props);
    if !same_parent {
        widgets.copy_window_movement_context(child_id, new_parent_id);
        inherit_strata(widgets, child_id);
        shift_descendant_levels(widgets, child_id, old_level);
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

/// The descendants keep their distance to a frame that got a level from a new parent.
fn shift_descendant_levels(widgets: &mut WidgetRegistry, id: u64, old_level: i32) {
    let delta = widgets
        .get(id)
        .map_or(0, |frame| frame.frame_level - old_level);
    if delta != 0 {
        propagate_strata_level_pub(widgets, id, delta);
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
    // Without a parent: strata MEDIUM, level 0 (clean-room answer 685).
    let (strata, level) = parent_props.map_or((FrameStrata::Medium, 0), |(strata, level, _, _)| {
        (strata, frame.level_under(level))
    });
    if !frame.has_fixed_frame_strata {
        frame.frame_strata = strata;
    }
    frame.move_level(level);
}

fn attach_to_new_parent(widgets: &mut WidgetRegistry, child_id: u64, new_parent_id: Option<u64>) {
    if let Some(new_pid) = new_parent_id
        && let Some(new_parent) = widgets.get_mut_visual(new_pid)
    {
        new_parent.children.push(child_id);
    }
}

/// The strata of a frame goes down to each descendant without a fixed strata.
pub fn inherit_strata(widgets: &mut WidgetRegistry, root_id: u64) {
    let Some(root) = widgets.get(root_id) else {
        return;
    };
    let strata = root.frame_strata;
    let mut queue = root.children.clone();
    while let Some(child_id) = queue.pop() {
        let Some(child) = widgets.get_mut_visual(child_id) else {
            continue;
        };
        if !child.has_fixed_frame_strata {
            child.frame_strata = strata;
            queue.extend(child.children.iter().copied());
        }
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
