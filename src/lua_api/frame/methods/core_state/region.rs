//! Region-query methods: IsRectValid, IsMouseMotionFocus, IsObjectLoaded,
//! IsMouseOver, StopAnimating, GetSourceLocation, Intersects,
//! IsDrawLayerEnabled, SetDrawLayerEnabled.

use super::helpers::{frame_id, opt_f32};
use crate::lua_api::methods::{borrow_state, borrow_state_mut, create_string, extract_frame_id};
use crate::lua_bridge::FromStack;
use crate::lua_bridge::stack_val;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

/// CLEANROOM-VERIFIED (R48): read cached validity without resolving the rect.
pub fn is_rect_valid(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id(state, 1)?;
    let sim = borrow_state(state)?;
    let result = sim.widgets.get(id).is_some_and(|frame| frame.rect_valid);
    drop(sim);
    state.push(Val::Bool(result));
    Ok(1)
}

pub fn is_mouse_motion_focus(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id(state, 1)?;
    super::super::forbidden_aspects::ensure_forbidden_aspect_absent(state, id, "QueryFocus")?;
    let sim = borrow_state(state)?;
    let result = sim.hovered_frame == Some(id);
    drop(sim);
    state.push(Val::Bool(result));
    Ok(1)
}

pub fn is_object_loaded(state: &mut LuaState) -> LuaResult<u32> {
    let _id = frame_id(state, 1)?;
    state.push(Val::Bool(true));
    Ok(1)
}

pub fn is_mouse_over(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id(state, 1)?;
    // Vendor order: offsetTop, offsetBottom, offsetLeft, offsetRight.
    let offsets = [2, 3, 4, 5].map(|index| opt_f32(state, index));
    let fresh = crate::lua_api::rect_geometry::refresh_cached_rect(state, id)?;
    let sim = borrow_state(state)?;
    let result = is_mouse_over_bounds(&sim, id, fresh, offsets);
    drop(sim);
    state.push(Val::Bool(result));
    Ok(1)
}

/// INFERRED from vendor calls (clean-room 164 is open): the offsets move the
/// edges with WoW's upward y, so a positive top or right and a negative bottom
/// or left make the area larger.
fn is_mouse_over_bounds(
    state: &crate::lua_api::SimState,
    id: u64,
    fresh: Option<crate::LayoutRect>,
    [top, bottom, left, right]: [f32; 4],
) -> bool {
    let Some((mouse_x, mouse_y)) = state.mouse_position else {
        return false;
    };
    let Some(frame) = state.widgets.get(id) else {
        return false;
    };
    if !frame.visible || !can_query_pointer_geometry(frame) {
        return false;
    }
    let Some(rect) = fresh.or(frame.layout_rect) else {
        return false;
    };
    let rect = crate::layout::apply_scroll_offsets(&state.widgets, id, rect);
    let min = (rect.x + left, rect.y - top);
    let max = (rect.x + rect.width + right, rect.y + rect.height - bottom);
    let strict = frame.widget_type == crate::widget::WidgetType::Line;
    holds_point(min, max, (mouse_x, mouse_y), strict)
}

/// VERIFIED (clean-room 154): a Line compares strictly, so a rect without width
/// or height holds no point. The other regions include the edges.
fn holds_point(min: (f32, f32), max: (f32, f32), (x, y): (f32, f32), strict: bool) -> bool {
    if strict {
        x > min.0 && x < max.0 && y > min.1 && y < max.1
    } else {
        x >= min.0 && x <= max.0 && y >= min.1 && y <= max.1
    }
}

fn can_query_pointer_geometry(frame: &crate::widget::Frame) -> bool {
    use crate::client_profile::ACTIVE;
    // INFERRED: ScriptRegions and the unmodified highlight pin need geometry without input flags.
    ACTIVE.shares_retail_12_api() || frame.accepts_mouse()
}

pub fn stop_animating(state: &mut LuaState) -> LuaResult<u32> {
    let _id = frame_id(state, 1)?;
    Ok(0)
}

pub fn get_source_location(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id(state, 1)?;
    let sim = borrow_state(state)?;
    let Some(frame) = sim.widgets.get(id) else {
        drop(sim);
        state.push(Val::Nil);
        return Ok(1);
    };
    let location = frame
        .source_location
        .clone()
        .or_else(|| source_location_for_owner(&sim, frame.owner_addon));
    drop(sim);
    match location {
        Some(loc) => {
            let val = create_string(state, &loc);
            state.push(val);
        }
        None => {
            state.push(Val::Nil);
        }
    }
    Ok(1)
}

fn source_location_for_owner(
    state: &crate::lua_api::state::SimState,
    owner_addon: Option<u16>,
) -> Option<String> {
    let addon = owner_addon.and_then(|idx| state.addons.get(idx as usize))?;
    let folder = addon.folder_name.as_str();
    if folder == "__BuiltIn" {
        return Some("Interface/FrameXML".to_string());
    }
    Some(format!("Interface/AddOns/{folder}"))
}

pub fn intersects(state: &mut LuaState) -> LuaResult<u32> {
    let this_id = frame_id(state, 1)?;
    let other_val = stack_val(state, 2);
    let Some(other_id) = extract_frame_id(state, other_val) else {
        state.push(Val::Bool(false));
        return Ok(1);
    };
    let this_fresh = crate::lua_api::rect_geometry::refresh_cached_rect(state, this_id)?;
    let other_fresh = crate::lua_api::rect_geometry::refresh_cached_rect(state, other_id)?;
    let sim = borrow_state(state)?;
    let this_rect = this_fresh.or_else(|| sim.widgets.get(this_id).and_then(|f| f.layout_rect));
    let other_rect = other_fresh.or_else(|| sim.widgets.get(other_id).and_then(|f| f.layout_rect));
    let result = this_rect
        .zip(other_rect)
        .is_some_and(|(a, b)| layout_rects_intersect(a, b));
    drop(sim);
    state.push(Val::Bool(result));
    Ok(1)
}

fn layout_rects_intersect(a: crate::LayoutRect, b: crate::LayoutRect) -> bool {
    let left = a.x.max(b.x);
    let top = a.y.max(b.y);
    let right = (a.x + a.width).min(b.x + b.width);
    let bottom = (a.y + a.height).min(b.y + b.height);
    right > left && bottom > top
}

pub fn is_draw_layer_enabled(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id(state, 1)?;
    let layer_name = String::from_stack(state, 2)?;
    let Some(layer) = crate::widget::DrawLayer::from_str(&layer_name) else {
        state.push(Val::Bool(false));
        return Ok(1);
    };
    let sim = borrow_state(state)?;
    let result = sim
        .widgets
        .get(id)
        .map(|frame| frame.is_draw_layer_enabled(layer))
        .unwrap_or(false);
    drop(sim);
    state.push(Val::Bool(result));
    Ok(1)
}

pub fn set_draw_layer_enabled(state: &mut LuaState) -> LuaResult<u32> {
    use super::helpers::arg_bool;
    let id = frame_id(state, 1)?;
    let layer_name = String::from_stack(state, 2)?;
    let enabled = arg_bool(state, 3);
    let Some(layer) = crate::widget::DrawLayer::from_str(&layer_name) else {
        return Ok(0);
    };
    let mut sim = borrow_state_mut(state)?;
    if let Some(frame) = sim.widgets.get_mut_visual(id) {
        frame.set_draw_layer_enabled(layer, enabled);
    }
    Ok(0)
}
