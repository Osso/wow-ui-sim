//! Input and behaviour attributes of one XML node of a frame.
//!
//! Every node applies them the same way: the intrinsic node, each template and
//! then the element. An absent attribute changes nothing.

use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::SimState;
use crate::xml::FrameXml;

pub(crate) fn apply_node_flags(state: &mut SimState, frame_id: u64, node: &FrameXml) {
    enable_node_input(state, frame_id, node);
    set_node_flags(state, frame_id, node);
    set_node_hit_rect_insets(state, frame_id, node);
}

/// The input attributes only switch on. `false` does nothing.
fn enable_node_input(state: &mut SimState, frame_id: u64, node: &FrameXml) {
    let mouse = node.enable_mouse == Some(true);
    let clicks = mouse || node.enable_mouse_clicks == Some(true);
    let motion = mouse || node.enable_mouse_motion == Some(true);
    if clicks || motion {
        state.change_hit_grid_input(frame_id, |frame| {
            frame.mouse_enabled |= clicks;
            frame.mouse_motion_enabled |= motion;
        });
    }
    if node.enable_keyboard == Some(true)
        && let Some(frame) = state.widgets.get_mut(frame_id)
    {
        frame.keyboard_enabled = true;
    }
}

/// The last explicit value of these attributes wins.
fn set_node_flags(state: &mut SimState, frame_id: u64, node: &FrameXml) {
    if let Some(toplevel) = node.toplevel {
        state.set_frame_toplevel(frame_id, toplevel);
    }
    set_render_group_flags(state, frame_id, node);
    if let Some(clamped) = node.clamped_to_screen {
        state.widgets.set_screen_clamp_enabled(frame_id, clamped);
    }
    let Some(frame) = state.widgets.get_mut(frame_id) else {
        return;
    };
    if let Some(movable) = node.movable {
        frame.movable = movable;
    }
    if let Some(resizable) = node.resizable {
        frame.resizable = resizable;
    }
    if let Some(dont_save) = node.dont_save_position {
        frame.dont_save_position = dont_save;
    }
}

/// `flattenRenderLayers` and `frameBuffer` make a render group. The Wrath schema
/// declares neither attribute, so Wrath ignores them.
fn set_render_group_flags(state: &mut SimState, frame_id: u64, node: &FrameXml) {
    if ACTIVE == ClientProfile::Wrath {
        return;
    }
    if let Some(flattens) = node.flatten_render_layers {
        state.set_frame_flattens_render_layers(frame_id, flattens);
    }
    if let Some(enabled) = node.frame_buffer {
        state.set_frame_is_frame_buffer(frame_id, enabled);
    }
}

/// A `HitRectInsets` element replaces all four insets.
fn set_node_hit_rect_insets(state: &mut SimState, frame_id: u64, node: &FrameXml) {
    if let Some(insets) = node.hit_rect_insets()
        && let Some(frame) = state.widgets.get_mut(frame_id)
    {
        frame.hit_rect_insets = (insets.left(), insets.right(), insets.top(), insets.bottom());
    }
}
