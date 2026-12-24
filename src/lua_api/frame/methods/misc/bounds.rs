//! Frame bounds, resize, and position offset methods.

use crate::lua_api::frame::methods::methods_helpers::{
    can_change_protected_state_for, emit_addon_action_blocked,
};
use crate::lua_api::methods::{borrow_state, borrow_state_mut, frame_id_from_stack};
use crate::lua_bridge::{FromStack, IntoStack, stack_val, table_set_rust_fn_static};
use crate::widget::clamp_geometry::{
    inset_to_public, inset_to_storage, uses_retail_clamp_producers,
};
use rilua::vm::gc::arena::GcRef;
use rilua::vm::state::LuaState;
use rilua::vm::table::Table;
use rilua::{LuaResult, Val};

pub fn register(state: &mut LuaState, mt: GcRef<Table>) -> LuaResult<()> {
    table_set_rust_fn_static(state, mt, "GetBoundsRect", get_bounds_rect)?;
    table_set_rust_fn_static(state, mt, "GetClampRectInsets", get_clamp_rect_insets)?;
    table_set_rust_fn_static(state, mt, "GetResizeBounds", get_resize_bounds)?;
    table_set_rust_fn_static(state, mt, "SetClampRectInsets", set_clamp_rect_insets)?;
    table_set_rust_fn_static(state, mt, "SetMinResize", set_min_resize)?;
    table_set_rust_fn_static(state, mt, "SetMaxResize", set_max_resize)?;
    table_set_rust_fn_static(state, mt, "SetResizeBounds", set_resize_bounds)?;
    table_set_rust_fn_static(state, mt, "SetPointsOffset", set_points_offset)?;
    table_set_rust_fn_static(state, mt, "UpdateHeight", update_height)?;
    Ok(())
}

pub fn get_bounds_rect(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let fresh = crate::lua_api::rect_geometry::refresh_cached_rect(state, id)?;
    let regions = shown_region_rects(state, id)?;
    let (left, bottom, width, height) = read_bounds_rect(state, id, fresh, regions)?;
    (left, bottom, width, height).into_stack(state)
}

fn read_bounds_rect(
    state: &mut LuaState,
    id: u64,
    fresh: Option<crate::LayoutRect>,
    regions: Vec<crate::LayoutRect>,
) -> LuaResult<(f64, f64, f64, f64)> {
    let sim = borrow_state(state)?;
    let Some(frame) = sim.widgets.get(id) else {
        return Ok((0.0, 0.0, 0.0, 0.0));
    };
    let own = fresh.or(frame.layout_rect);
    let Some(rect) = own.into_iter().chain(regions).reduce(enclosing) else {
        return Ok((0.0, 0.0, 0.0, 0.0));
    };
    let eff_scale = frame.effective_scale.max(1e-6);
    Ok((
        (rect.x / eff_scale) as f64,
        ((sim.screen_height - rect.y - rect.height) / eff_scale) as f64,
        (rect.width / eff_scale) as f64,
        (rect.height / eff_scale) as f64,
    ))
}

/// The layout rects of the shown regions of `id` that are valid.
///
/// VERIFIED (clean-room 154): each counts with its layout rect, so a Line adds
/// no thickness and a zero height does not reject it. UNKNOWN: child frames and
/// hidden regions (neither counts here).
fn shown_region_rects(state: &mut LuaState, id: u64) -> LuaResult<Vec<crate::LayoutRect>> {
    let regions = shown_regions(&borrow_state(state)?.widgets, id);
    let mut rects = Vec::with_capacity(regions.len());
    for region in regions {
        let fresh = crate::lua_api::rect_geometry::refresh_cached_rect(state, region)?;
        let sim = borrow_state(state)?;
        if let Some(frame) = sim.widgets.get(region).filter(|frame| frame.rect_valid) {
            rects.extend(fresh.or(frame.layout_rect));
        }
    }
    Ok(rects)
}

fn shown_regions(widgets: &crate::widget::WidgetRegistry, id: u64) -> Vec<u64> {
    use crate::widget::WidgetType;
    let is_shown_region = |child: &u64| {
        widgets.get(*child).is_some_and(|region| {
            region.visible
                && matches!(
                    region.widget_type,
                    WidgetType::Texture | WidgetType::FontString | WidgetType::Line
                )
        })
    };
    let children = widgets.get(id).map(|frame| frame.children.as_slice());
    children
        .unwrap_or_default()
        .iter()
        .copied()
        .filter(is_shown_region)
        .collect()
}

/// The smallest rect that holds both.
fn enclosing(a: crate::LayoutRect, b: crate::LayoutRect) -> crate::LayoutRect {
    let x = a.x.min(b.x);
    let y = a.y.min(b.y);
    crate::LayoutRect {
        x,
        y,
        width: (a.x + a.width).max(b.x + b.width) - x,
        height: (a.y + a.height).max(b.y + b.height) - y,
    }
}

pub fn get_clamp_rect_insets(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let (left, right, top, bottom) = borrow_state(state)?
        .widgets
        .get(id)
        .map(|f| f.clamp_rect_insets)
        .unwrap_or((0.0, 0.0, 0.0, 0.0));
    for stored in [left, right, top, bottom] {
        state.push(Val::Num(f64::from(inset_to_public(stored))));
    }
    Ok(4)
}

pub fn set_clamp_rect_insets(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let (insets, access_sample) = read_clamp_insets(state)?;
    if !can_change_protected_state_for(state, id) {
        emit_addon_action_blocked(state, id, "SetClampRectInsets");
        return Ok(0);
    }
    let mut sim = borrow_state_mut(state)?;
    if uses_retail_clamp_producers() && access_sample != 0 {
        if let Some(frame) = sim.widgets.get(id)
            && frame.prevent_secret_values
        {
            return Err(super::drag_input::clamp_method_error(
                state,
                frame,
                "SetClampRectInsets",
                "SetSecretValues",
                "Attempt to set secret values on an object that prevents secret values",
            ));
        }
        sim.widgets.notify_clamp_inset_secret_value(id);
    }
    if let Some(frame) = sim.widgets.get_mut_visual(id) {
        let [left, right, top, bottom] = insets;
        frame.clamp_rect_insets = (left, right, top, bottom);
    }
    Ok(0)
}

fn read_clamp_insets(state: &LuaState) -> LuaResult<([f32; 4], u8)> {
    let mut access = uses_retail_clamp_producers()
        .then(|| borrow_state(state).map(|sim| sim.clamp_inset_access_input.begin()))
        .transpose()?;
    let mut insets = [0.0; 4];
    for (position, inset) in insets.iter_mut().enumerate() {
        // A denied or otherwise failed real read does not mark the host model.
        *inset = inset_to_storage(clamp_dimension(state, position as i32 + 2)?);
        if let Some(access) = &mut access {
            access.accepted_dimension(position);
        }
    }
    let sample = access.map_or(0, |mut access| access.sample_then_restore());
    Ok((insets, sample))
}

fn clamp_dimension(state: &LuaState, index: i32) -> LuaResult<f32> {
    if !crate::client_profile::ACTIVE.uses_retail_model() {
        return Ok(f64::from_stack(state, index).unwrap_or(0.0) as f32);
    }
    let value = rilua::table_security::unwrap_secret(state, stack_val(state, index))?;
    let number = match value {
        Val::Num(number) => Some(number),
        Val::Str(r) => state
            .gc
            .string_arena
            .get(r)
            .and_then(|s| crate::c_api::parse_numeric_string(s.data())),
        _ => None,
    };
    number.map(|n| n as f32).ok_or_else(|| {
        rilua::runtime_error("Usage: self:SetClampRectInsets(left, right, top, bottom)")
    })
}

pub fn set_points_offset(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let x = f64::from_stack(state, 2)?;
    let y = f64::from_stack(state, 3)?;
    if !can_change_protected_state_for(state, id) {
        emit_addon_action_blocked(state, id, "SetPointsOffset");
        return Ok(0);
    }
    let mut sim = borrow_state_mut(state)?;
    if let Some(frame) = sim.widgets.get_mut_visual(id) {
        for anchor in &mut frame.anchors {
            anchor.x_offset = x as f32;
            anchor.y_offset = y as f32;
        }
    }
    sim.widgets.mark_rect_dirty(id);
    Ok(0)
}

pub fn get_resize_bounds(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let sim = borrow_state(state)?;
    let (min_width, min_height, max_width, max_height) = sim
        .widgets
        .get(id)
        .map(|frame| {
            let (min_width, min_height) = frame.resize_bounds_min;
            let (max_width, max_height) = frame
                .resize_bounds_max
                .map(|(w, h)| (Val::Num(w as f64), Val::Num(h as f64)))
                .unwrap_or((Val::Nil, Val::Nil));
            (min_width, min_height, max_width, max_height)
        })
        .unwrap_or((0.0_f32, 0.0_f32, Val::Nil, Val::Nil));
    drop(sim);
    state.push(Val::Num(min_width as f64));
    state.push(Val::Num(min_height as f64));
    state.push(max_width);
    state.push(max_height);
    Ok(4)
}

pub fn set_min_resize(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let min_width = read_optional_f32(state, 2);
    let min_height = read_optional_f32(state, 3);
    let mut sim = borrow_state_mut(state)?;
    if let Some(frame) = sim.widgets.get_mut_visual(id) {
        frame.resize_bounds_min = (min_width, min_height);
    }
    Ok(0)
}

pub fn set_max_resize(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let max_width = read_optional_max_f32(state, 2);
    let max_height = read_optional_max_f32(state, 3);
    let mut sim = borrow_state_mut(state)?;
    if let Some(frame) = sim.widgets.get_mut_visual(id) {
        frame.resize_bounds_max = max_width.zip(max_height);
    }
    Ok(0)
}

pub fn set_resize_bounds(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let min_width = read_optional_f32(state, 2);
    let min_height = read_optional_f32(state, 3);
    let max_width = read_optional_max_f32(state, 4);
    let max_height = read_optional_max_f32(state, 5);
    let mut sim = borrow_state_mut(state)?;
    if let Some(frame) = sim.widgets.get_mut_visual(id) {
        frame.resize_bounds_min = (min_width, min_height);
        frame.resize_bounds_max = max_width.zip(max_height);
    }
    Ok(0)
}

fn read_optional_f32(state: &mut LuaState, index: i32) -> f32 {
    match stack_val(state, index) {
        Val::Num(value) => value.max(0.0) as f32,
        _ => 0.0,
    }
}

fn read_optional_max_f32(state: &mut LuaState, index: i32) -> Option<f32> {
    match stack_val(state, index) {
        Val::Num(value) => Some(value.max(0.0) as f32),
        _ => None,
    }
}

fn update_height(_state: &mut LuaState) -> LuaResult<u32> {
    Ok(0)
}
