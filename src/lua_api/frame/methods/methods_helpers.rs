//! Pure frame helper functions shared by loader code and rilua method modules.

use crate::lua_api::frame::methods::core_state::identity::{object_type_name, public_name};
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::borrow_state;
use crate::widget::{Anchor, AnchorPoint, Frame, WidgetRegistry, WidgetType};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};
use rustc_hash::FxHashSet;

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

/// The one decision behind `SetAttribute`, `SetAttributeNoHandler` and
/// `CanChangeAttribute`: only lockdown on a protected frame refuses a tainted
/// caller (VERIFIED on Mists, clean-room 103). A Wrath grant from
/// `AllowAttributeChanges` lifts that refusal for one frame.
pub fn can_change_attribute_for(state: &mut LuaState, id: u64) -> bool {
    can_change_protected_state_for(state, id)
        || borrow_state(state).is_ok_and(|sim| sim.attribute_permissions.allows(id))
}

/// Combat lockdown on a protected frame, whoever the caller is.
pub(crate) fn lockdown_covers_frame(sim: &crate::lua_api::SimState, id: u64) -> bool {
    sim.in_combat_lockdown() && frame_blocks_protected_state(&sim.widgets, id)
}

/// Broad protection, the first result of `IsProtected` (clean-room 144, 149): a
/// frame is protected when it is explicitly protected, or when a child or a
/// frame anchored to it is protected, recursively. Nothing comes from its parent
/// or from its anchor targets. Wrath follows the same rules (INFERRED).
///
/// Derived on demand: the cost is the subtree plus the anchor dependents of `id`,
/// never a registry scan. Gates must test taint and lockdown first.
pub fn frame_blocks_protected_state(widgets: &WidgetRegistry, id: u64) -> bool {
    let mut pending = vec![id];
    let mut seen = FxHashSet::default();
    while let Some(id) = pending.pop() {
        let Some(frame) = widgets.get(id) else {
            continue;
        };
        if !seen.insert(id) {
            continue;
        }
        if frame.is_protected {
            return true;
        }
        let children = frame.children.iter().copied();
        pending.extend(children.filter(|&child| is_child_of(widgets, child, id)));
        pending.extend(frames_anchored_to(widgets, id));
    }
    false
}

/// `children` is the hierarchy `GetChildren` reports; skip entries since moved.
fn is_child_of(widgets: &WidgetRegistry, child: u64, parent: u64) -> bool {
    widgets
        .get(child)
        .is_some_and(|frame| frame.parent_id == Some(parent))
}

/// The reverse index can keep dropped dependencies, so check the active anchors.
fn frames_anchored_to(widgets: &WidgetRegistry, target: u64) -> impl Iterator<Item = u64> {
    let dependents = widgets.get_anchor_dependents(target).into_iter().flatten();
    dependents.copied().filter(move |&id| {
        widgets.get(id).is_some_and(|frame| {
            let mut targets = frame.anchors.iter().map(|anchor| anchor.relative_to_id);
            targets.any(|relative_to| relative_to == Some(target as usize))
        })
    })
}

pub(crate) fn format_object_method(name: Option<&str>, object_type: &str, method: &str) -> String {
    let label = name.unwrap_or(object_type);
    format!("{label}:{method}()")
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

/// Clean-room 432: the taint source, then `<name>:<action>()`. An object without a name shows its
/// type.
pub fn emit_addon_action_blocked(state: &mut LuaState, frame_id: u64, action: &str) {
    let blocked_action = borrow_state(state)
        .ok()
        .and_then(|sim| {
            sim.widgets.get(frame_id).map(|frame| {
                format_object_method(public_name(frame), object_type_name(frame), action)
            })
        })
        .unwrap_or_else(|| format!("{action}()"));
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
