//! Pure frame helper functions shared by loader code and rilua method modules.

use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::borrow_state;
use crate::widget::{Anchor, AnchorPoint, Frame, WidgetRegistry, WidgetType};
use rilua::Val;
use rilua::vm::state::LuaState;

pub(crate) fn numeric_f32(state: &LuaState, value: Val) -> Option<f32> {
    numeric_f64(state, value).map(|number| number as f32)
}

/// Convert a Lua number or numeric string without narrowing its precision.
pub(crate) fn numeric_f64(state: &LuaState, value: Val) -> Option<f64> {
    match value {
        Val::Num(number) => Some(number),
        Val::Str(reference) => state
            .gc
            .string_arena
            .get(reference)
            .and_then(|string| crate::c_api::helpers::parse_numeric_string(string.data())),
        _ => None,
    }
}

pub fn set_all_points_anchors_pub(frame: &mut Frame, parent_id: u64) {
    frame.anchors.push(Anchor {
        point: AnchorPoint::TopLeft,
        relative_to: None,
        relative_to_id: Some(parent_id as usize),
        relative_point: AnchorPoint::TopLeft,
        x_offset: 0.0,
        y_offset: 0.0,
    });
    frame.anchors.push(Anchor {
        point: AnchorPoint::BottomRight,
        relative_to: None,
        relative_to_id: Some(parent_id as usize),
        relative_point: AnchorPoint::BottomRight,
        x_offset: 0.0,
        y_offset: 0.0,
    });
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

/// Whether a protected frame method runs: lockdown refuses only tainted callers.
pub fn can_change_protected_state_for(state: &mut LuaState, id: u64) -> bool {
    if rilua::api::state_is_secure(state) {
        return true;
    }
    let Ok(sim) = borrow_state(state) else {
        return true;
    };
    !lockdown_covers_frame(&sim, id)
}

/// Combat lockdown on a protected frame, whoever the caller is.
pub(crate) fn lockdown_covers_frame(sim: &crate::lua_api::SimState, id: u64) -> bool {
    sim.in_combat_lockdown() && frame_blocks_protected_state(&sim.widgets, id)
}

/// The one decision behind `SetAttribute`, `SetAttributeNoHandler` and
/// `CanChangeAttribute`: only lockdown on a protected frame refuses a tainted
/// caller (VERIFIED on Mists, clean-room 103). A Wrath grant from
/// `AllowAttributeChanges` lifts that refusal for one frame.
pub fn can_change_attribute_for(state: &mut LuaState, id: u64) -> bool {
    can_change_protected_state_for(state, id)
        || borrow_state(state).is_ok_and(|sim| sim.attribute_permissions.allows(id))
}

pub fn frame_blocks_protected_state(widgets: &WidgetRegistry, id: u64) -> bool {
    frame_is_protected(widgets, id)
        || frame_has_protected_descendant(widgets, id)
        || frame_anchor_references_protected_state(widgets, id)
}

pub(crate) fn format_object_method(name: Option<&str>, object_type: &str, method: &str) -> String {
    let label = name.unwrap_or(object_type);
    format!("{label}:{method}()")
}

pub fn emit_addon_action_blocked(state: &mut LuaState, frame_id: u64, action: &str) {
    let blocked_action = borrow_state(state)
        .ok()
        .and_then(|sim| {
            sim.widgets
                .get(frame_id)
                .and_then(|frame| frame.name.as_deref())
                .map(|name| format!("{name}:{action}()"))
        })
        .unwrap_or_else(|| action.to_string());
    let owner = state.call_stack[..=state.ci]
        .iter()
        .rev()
        .find_map(|frame| frame.taint.clone())
        .expect("blocked protected action must have a tainted caller");
    let owner = crate::lua_api::methods::create_string(state, &owner);
    let blocked_action = crate::lua_api::methods::create_string(state, &blocked_action);
    let _ = dispatch_event_now(state, "ADDON_ACTION_BLOCKED", &[owner, blocked_action]);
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
    let parent_changed = state
        .widgets
        .get(tex_id)
        .is_some_and(|texture| texture.parent_key.as_deref() != Some(key));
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
    }
    state.widgets.mark_rect_dirty(button_id);
}

fn create_button_texture_child(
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
    texture_id
}

fn new_button_texture_child(state: &crate::lua_api::SimState, button_id: u64, key: &str) -> Frame {
    let mut texture = Frame::new(WidgetType::Texture, None, Some(button_id));
    set_all_points_anchors_pub(&mut texture, button_id);
    texture.parent_key = Some(key.to_string());
    apply_button_texture_defaults(&mut texture, state, button_id, key);
    texture
}

fn apply_button_texture_defaults(
    texture: &mut Frame,
    state: &crate::lua_api::SimState,
    button_id: u64,
    key: &str,
) {
    if key == "HighlightTexture" {
        texture.draw_layer = crate::widget::DrawLayer::Highlight;
        texture.alpha_mode = Some("ADD".to_string());
        texture.blend_mode = crate::render::BlendMode::Additive;
    }
    if let Some(parent) = state.widgets.get(button_id) {
        texture.frame_strata = parent.frame_strata;
        texture.frame_level = parent.frame_level + 1;
        texture.layout_rect = parent.layout_rect;
    }
}

fn frame_is_protected(widgets: &WidgetRegistry, id: u64) -> bool {
    widgets.get(id).is_some_and(|frame| frame.is_protected)
}

/// Walks the frame's `children` lists (the hierarchy `GetChildren` reports),
/// so a check costs the subtree size rather than a registry scan per level:
/// it runs on every insecure protected-state call in combat, and the registry
/// holds the whole Blizzard UI.
fn frame_has_protected_descendant(widgets: &WidgetRegistry, id: u64) -> bool {
    let mut pending = vec![id];
    while let Some(parent_id) = pending.pop() {
        let Some(parent) = widgets.get(parent_id) else {
            continue;
        };
        for &child_id in &parent.children {
            let Some(child) = widgets.get(child_id) else {
                continue;
            };
            if child.parent_id != Some(parent_id) {
                continue;
            }
            if child.is_protected {
                return true;
            }
            pending.push(child_id);
        }
    }
    false
}

fn frame_anchor_references_protected_state(widgets: &WidgetRegistry, id: u64) -> bool {
    widgets.get(id).is_some_and(|frame| {
        frame.anchors.iter().any(|anchor| {
            anchor
                .relative_to_id
                .is_some_and(|relative_to_id| frame_is_protected(widgets, relative_to_id as u64))
        })
    })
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

    #[test]
    fn protected_grandchild_blocks_every_ancestor() {
        let widgets = registry(&[
            (1, None, false),
            (2, Some(1), false),
            (3, Some(2), true),
            (4, None, false),
        ]);
        assert!(frame_has_protected_descendant(&widgets, 1));
        assert!(frame_has_protected_descendant(&widgets, 2));
        assert!(!frame_has_protected_descendant(&widgets, 3));
        assert!(!frame_has_protected_descendant(&widgets, 4));
        assert!(frame_blocks_protected_state(&widgets, 1));
        assert!(!frame_blocks_protected_state(&widgets, 4));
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
        assert!(!frame_has_protected_descendant(&widgets, 1));
        assert!(!frame_has_protected_descendant(&widgets, 2));
        assert!(frame_has_protected_descendant(&widgets, 4));
    }
}
