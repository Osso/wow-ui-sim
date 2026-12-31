//! Input and behaviour attributes of one XML node of a frame.
//!
//! Every node applies them the same way: the intrinsic node, each template and
//! then the element. An absent attribute changes nothing.

use crate::client_profile::{ACTIVE, ClientProfile, HAS_ROUND_LAYOUT, XML_HAS_LAYOUT_FLAGS};
use crate::lua_api::SimState;
use crate::lua_api::frame::methods::core_state::{
    alpha::store_ignore_parent_alpha, scale::store_ignore_parent_scale,
};
use crate::widget::WidgetType;
use crate::xml::FrameXml;

pub(crate) fn apply_node_flags(state: &mut SimState, frame_id: u64, node: &FrameXml) {
    enable_node_input(state, frame_id, node);
    set_node_flags(state, frame_id, node);
    set_node_hit_rect_insets(state, frame_id, node);
    set_widget_values(state, frame_id, node);
    if let Some(rounds) = node
        .round_layout_to_nearest_pixel
        .filter(|_| HAS_ROUND_LAYOUT)
        && let Some(frame) = state.widgets.get_mut_visual(frame_id)
    {
        frame.round_layout_to_nearest_pixel = rounds;
        state.widgets.mark_rect_dirty(frame_id);
    }
    if XML_HAS_LAYOUT_FLAGS {
        set_parent_independence(state, frame_id, node);
        set_layout_flags(state, frame_id, node);
        set_button_lists(state, frame_id, node);
    }
}

/// `checked` of a CheckButton and `hyperlinkFormat` of a SimpleHTML.
fn set_widget_values(state: &mut SimState, frame_id: u64, node: &FrameXml) {
    let Some(widget_type) = state.widgets.get(frame_id).map(|frame| frame.widget_type) else {
        return;
    };
    if let Some(checked) = node.checked
        && widget_type == WidgetType::CheckButton
    {
        state.set_button_checked(frame_id, checked);
    }
    if let Some(format) = &node.hyperlink_format
        && widget_type == WidgetType::SimpleHTML
        && let Some(frame) = state.widgets.get_mut_visual(frame_id)
    {
        let data = frame.simple_html.get_or_insert_with(Default::default);
        data.hyperlink_format = format.clone();
    }
}

fn set_parent_independence(state: &mut SimState, frame_id: u64, node: &FrameXml) {
    if let Some(ignore) = node.ignore_parent_alpha {
        store_ignore_parent_alpha(state, frame_id, ignore);
    }
    if let Some(ignore) = node.ignore_parent_scale {
        store_ignore_parent_scale(state, frame_id, ignore);
    }
}

fn set_layout_flags(state: &mut SimState, frame_id: u64, node: &FrameXml) {
    if let Some(collapses) = node.collapses_layout {
        state.widgets.set_collapses_layout(frame_id, collapses);
    }
    let Some(frame) = state.widgets.get_mut(frame_id) else {
        return;
    };
    if let Some(ignores) = node.ignore_children_for_bounds {
        frame.ignoring_children_for_bounds = ignores;
    }
    if let Some(fixed) = node.fixed_frame_strata {
        frame.has_fixed_frame_strata = fixed;
    }
}

/// Each list replaces the earlier one, as `RegisterForDrag` and `SetPassThroughButtons` do.
fn set_button_lists(state: &mut SimState, frame_id: u64, node: &FrameXml) {
    let Some(frame) = state.widgets.get_mut(frame_id) else {
        return;
    };
    if let Some(list) = &node.register_for_drag {
        frame.registered_drag_buttons = listed_names(list).map(str::to_owned).collect();
    }
    if let Some(list) = &node.pass_through_buttons {
        frame.pass_through_buttons = listed_names(list).map(str::to_ascii_lowercase).collect();
    }
}

/// The names of an attribute that is a list with commas.
pub(super) fn listed_names(list: &str) -> impl Iterator<Item = &str> {
    list.split(',')
        .map(str::trim)
        .filter(|name| !name.is_empty())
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

/// The last explicit value of these attributes wins. `toplevel` follows `hidden`:
/// see `apply_xml_node_visibility`.
fn set_node_flags(state: &mut SimState, frame_id: u64, node: &FrameXml) {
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
