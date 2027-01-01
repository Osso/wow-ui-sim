use crate::lua_api::methods::borrow_state;
use crate::widget::Anchor;
use crate::widget::AnchorPoint;
use crate::widget::Frame;
#[cfg(test)]
use crate::widget::WidgetRegistry;
use crate::widget::WidgetType;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};
pub use sim_base::lua_api::frame::methods::methods_helpers::can_change_protected_state_for;
pub use sim_base::lua_api::frame::methods::methods_helpers::emit_addon_action_blocked;
pub(crate) use sim_base::lua_api::frame::methods::methods_helpers::format_object_method;
pub use sim_base::lua_api::frame::methods::methods_helpers::frame_blocks_protected_state;
pub(crate) use sim_base::lua_api::frame::methods::methods_helpers::lockdown_covers_frame;
pub(crate) use sim_base::lua_api::frame::methods::methods_helpers::numeric_f32;
pub(crate) use sim_base::lua_api::frame::methods::methods_helpers::numeric_f64;

pub fn set_all_points_anchors_pub(frame: &mut Frame, parent_id: u64) {
    frame.anchors.push(Anchor {
        point: AnchorPoint::TopLeft,
        relative_to_id: Some(parent_id as usize),
        relative_point: AnchorPoint::TopLeft,
        x_offset: 0.0,
        y_offset: 0.0,
    });
    frame.anchors.push(Anchor {
        point: AnchorPoint::BottomRight,
        relative_to_id: Some(parent_id as usize),
        relative_point: AnchorPoint::BottomRight,
        x_offset: 0.0,
        y_offset: 0.0,
    });
}

/// The texture object of a `Set…Texture(asset)` call, or None for nil, a name or a file ID.
/// Another object, another type and a missing argument give the usage error (clean-room answer 449;
/// the missing argument is INFERRED).
pub(crate) fn texture_object_argument(state: &mut LuaState, usage: &str) -> LuaResult<Option<u64>> {
    let asset = crate::lua_bridge::stack_val(state, 2);
    if let Some(object) = crate::lua_api::methods::extract_frame_id(state, asset) {
        let is_texture = borrow_state(state)?
            .widgets
            .get(object)
            .is_some_and(|region| region.widget_type == WidgetType::Texture);
        if is_texture {
            return Ok(Some(object));
        }
    }
    match asset {
        Val::Num(_) | Val::Str(_) => Ok(None),
        Val::Nil if state.top - state.base >= 2 => Ok(None),
        _ => Err(rilua::runtime_error(format!("Usage: {usage}"))),
    }
}

pub fn get_or_create_button_texture(
    state: &mut crate::lua_api::SimState,
    button_id: u64,
    key: &str,
) -> u64 {
    if let Some(tex_id) = button_texture_child_id(state, button_id, key) {
        return refresh_button_texture_child(state, button_id, key, tex_id);
    }
    create_button_texture_child(state, button_id, key)
}

/// The one decision behind `SetAttribute`, `SetAttributeNoHandler` and
/// `CanChangeAttribute`: only lockdown on a protected frame refuses a tainted
/// caller (VERIFIED on Mists, clean-room 103). A Wrath grant from
/// `AllowAttributeChanges` lifts that refusal for one frame.
pub fn can_change_attribute_for(state: &mut LuaState, id: u64) -> bool {
    can_change_protected_state_for(state, id)
        || borrow_state(state).is_ok_and(|sim| sim.attribute_permissions.allows(id))
}

/// An error that the client reports for an object: it cuts the whole message to 199 bytes,
/// also the taint line (VERIFIED for Retail, PTR, Forever and Mists, clean-room 405 and 407).
pub(crate) fn object_error(mut message: String) -> rilua::LuaError {
    const MAX_MESSAGE_BYTES: usize = 199;
    message.truncate(message.floor_char_boundary(MAX_MESSAGE_BYTES));
    rilua::runtime_error(message)
}

/// Reports the blocked action and returns true when lockdown refuses the caller.
pub(crate) fn refuse_protected_change(state: &mut LuaState, id: u64, action: &str) -> bool {
    let refused = !can_change_protected_state_for(state, id);
    if refused {
        emit_addon_action_blocked(state, id, action);
    }
    refused
}

fn button_texture_child_id(
    state: &crate::lua_api::SimState,
    button_id: u64,
    key: &str,
) -> Option<u64> {
    let button = state.widgets.get(button_id)?;
    if let Some(tex_id) = button.children_keys.get(key).copied() {
        return Some(tex_id);
    }

    button.children.iter().copied().find(|child_id| {
        state
            .widgets
            .get(*child_id)
            .is_some_and(|child| child.parent_key.as_deref() == Some(key))
    })
}

fn refresh_button_texture_child(
    state: &mut crate::lua_api::SimState,
    button_id: u64,
    key: &str,
    tex_id: u64,
) -> u64 {
    let (children_changed, needs_anchors, parent_changed) =
        button_texture_child_refresh_needs(state, button_id, key, tex_id);
    if children_changed || needs_anchors || parent_changed {
        apply_button_texture_child_refresh(
            state,
            button_id,
            key,
            tex_id,
            children_changed,
            needs_anchors,
        );
    }
    tex_id
}

fn button_texture_child_refresh_needs(
    state: &crate::lua_api::SimState,
    button_id: u64,
    key: &str,
    tex_id: u64,
) -> (bool, bool, bool) {
    let children_changed = state
        .widgets
        .get(button_id)
        .is_some_and(|button| button.children_keys.get(key).copied() != Some(tex_id));
    let needs_anchors = state
        .widgets
        .get(tex_id)
        .is_some_and(|texture| texture.anchors.is_empty());
    let parent_changed = state.widgets.get(tex_id).is_some_and(|texture| {
        texture.parent_key.as_deref() != Some(key) || !texture.is_slot_texture
    });
    (children_changed, needs_anchors, parent_changed)
}

fn apply_button_texture_child_refresh(
    state: &mut crate::lua_api::SimState,
    button_id: u64,
    key: &str,
    tex_id: u64,
    children_changed: bool,
    needs_anchors: bool,
) {
    if children_changed && let Some(button) = state.widgets.get_mut_visual(button_id) {
        button.children_keys.insert(key.to_string(), tex_id);
    }
    if let Some(texture) = state.widgets.get_mut_visual(tex_id) {
        if needs_anchors {
            set_all_points_anchors_pub(texture, button_id);
        }
        texture.parent_key = Some(key.to_string());
        texture.is_slot_texture = true;
    }
    state.widgets.mark_rect_dirty(button_id);
}

pub(crate) fn create_button_texture_child(
    state: &mut crate::lua_api::SimState,
    button_id: u64,
    key: &str,
) -> u64 {
    let texture = new_button_texture_child(state, button_id, key);
    let texture_id = texture.id;
    state.widgets.register(texture);
    state.widgets.add_child(button_id, texture_id);

    if let Some(frame) = state.widgets.get_mut_visual(button_id) {
        frame.children_keys.insert(key.to_string(), texture_id);
    }
    state.widgets.mark_rect_dirty(button_id);
    state.refresh_subtree_in_buckets(texture_id);
    texture_id
}

fn new_button_texture_child(state: &crate::lua_api::SimState, button_id: u64, key: &str) -> Frame {
    let mut texture = Frame::new(WidgetType::Texture, None, Some(button_id));
    set_all_points_anchors_pub(&mut texture, button_id);
    texture.parent_key = Some(key.to_string());
    texture.is_slot_texture = true;
    texture.visible = state.widgets.new_slot_texture_is_shown(button_id, key);
    apply_button_texture_defaults(&mut texture, state, button_id, key);
    texture
}

fn apply_button_texture_defaults(
    texture: &mut Frame,
    state: &crate::lua_api::SimState,
    button_id: u64,
    key: &str,
) {
    texture.draw_layer = crate::widget::slot_draw_layer(key);
    if key == "HighlightTexture" {
        texture.alpha_mode = Some("ADD".to_string());
        texture.blend_mode = crate::render::BlendMode::Additive;
    }
    if let Some(parent) = state.widgets.get(button_id) {
        texture.frame_strata = parent.frame_strata;
        texture.frame_level = parent.frame_level + 1;
        texture.layout_rect = parent.layout_rect;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn frame(id: u64, parent_id: Option<u64>, is_protected: bool) -> Frame {
        let mut frame = Frame {
            id,
            parent_id,
            ..Default::default()
        };
        frame.is_protected = is_protected;
        frame
    }

    fn registry(frames: &[(u64, Option<u64>, bool)]) -> WidgetRegistry {
        let mut widgets = WidgetRegistry::default();
        for &(id, parent_id, is_protected) in frames {
            widgets.register(frame(id, parent_id, is_protected));
            if let Some(parent_id) = parent_id {
                widgets.add_child(parent_id, id);
            }
        }
        widgets
    }

    fn anchor(widgets: &mut WidgetRegistry, id: u64, target: u64) {
        let frame = widgets.get_mut(id).expect("registered frame");
        let point = AnchorPoint::TopLeft;
        frame.set_point(point, Some(target as usize), point, 0.0, 0.0);
        widgets.add_anchor_dependent(target, id);
    }

    fn protected_ids(widgets: &WidgetRegistry, count: u64) -> Vec<u64> {
        (1..=count)
            .filter(|&id| frame_blocks_protected_state(widgets, id))
            .collect()
    }

    #[test]
    fn protected_grandchild_blocks_every_ancestor() {
        let widgets = registry(&[
            (1, None, false),
            (2, Some(1), false),
            (3, Some(2), true),
            (4, None, false),
        ]);
        assert_eq!(protected_ids(&widgets, 4), [1, 2, 3]);
    }

    #[test]
    fn protection_does_not_pass_to_children() {
        let widgets = registry(&[(1, None, true), (2, Some(1), false), (3, Some(1), false)]);
        assert_eq!(protected_ids(&widgets, 3), [1]);
    }

    #[test]
    fn reparenting_moves_the_protected_descendant() {
        let mut widgets = registry(&[
            (1, None, false),
            (2, Some(1), false),
            (3, Some(2), true),
            (4, None, false),
        ]);
        widgets.add_child(4, 3);
        assert_eq!(protected_ids(&widgets, 4), [3, 4]);
    }

    /// Protected 1 anchors to 2, 2 anchors to 3 and 3 has parent 4; 5 anchors to 1.
    #[test]
    fn protection_follows_anchor_targets_and_their_parents() {
        let mut widgets = registry(&[
            (1, None, true),
            (2, None, false),
            (4, None, false),
            (3, Some(4), false),
            (5, None, false),
        ]);
        anchor(&mut widgets, 1, 2);
        anchor(&mut widgets, 2, 3);
        anchor(&mut widgets, 5, 1);
        assert_eq!(protected_ids(&widgets, 5), [1, 2, 3, 4]);

        widgets.get_mut(2).expect("frame 2").clear_all_points();
        assert_eq!(protected_ids(&widgets, 5), [1, 2], "dropped anchor");
    }
}
