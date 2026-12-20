//! Color, vertex color, desaturation, and color-table helpers.

use super::super::super::core_state::alpha::store_region_alpha;
use super::super::shared::{
    rgba_from_stack, rgba_with_alpha_presence_from_stack, val_to_bool, val_to_f64,
};
#[cfg(feature = "retail-12-0-0")]
use crate::lua_api::methods::table_get;
use crate::lua_api::methods::{borrow_state, borrow_state_mut, frame_id_from_stack};
use crate::lua_bridge::{IntoStack, stack_val};
use crate::widget::{WidgetType, texture_alpha_byte, texture_alpha_from_byte};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

pub(super) fn set_color_texture(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let Some(color) = rgba_from_stack(state, 2) else {
        return Ok(0);
    };
    let mut sim = borrow_state_mut(state)?;
    if let Some(frame) = sim.widgets.get_mut_visual(id) {
        frame.color_texture = Some(color);
        clear_texture_sources(frame);
    }
    Ok(0)
}

fn clear_texture_sources(frame: &mut crate::widget::Frame) {
    frame.secret_texture = false;
    frame.texture = None;
    frame.texture_source_dimensions = None;
    frame.texture_file_data_id = None;
    frame.atlas = None;
    frame.atlas_tex_coords = None;
}

pub(super) fn set_vertex_color(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let Some((mut color, has_alpha)) = rgba_with_alpha_presence_from_stack(state, 2) else {
        return Ok(0);
    };
    let mut sim = borrow_state_mut(state)?;
    let Some(frame) = sim.widgets.get(id) else {
        return Ok(0);
    };
    let is_texture = frame.widget_type == WidgetType::Texture;
    let leaves_gradient = is_texture && frame.gradient.is_some();
    let alpha = color.a;
    if is_texture {
        color.a = 1.0;
    }
    let changed = frame.vertex_color != Some(color) || leaves_gradient;
    if changed && let Some(frame) = sim.widgets.get_mut_visual(id) {
        frame.vertex_color = Some(color);
        if leaves_gradient {
            frame.gradient = None;
        }
    }
    if is_texture && (has_alpha || leaves_gradient) {
        store_region_alpha(
            &mut sim,
            id,
            texture_alpha_from_byte(texture_alpha_byte(alpha)),
        );
    }
    Ok(0)
}

#[cfg(feature = "retail-12-0-0")]
pub(super) fn set_vertex_color_from_boolean(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let Val::Bool(condition) = stack_val(state, 2) else {
        return Err(rilua::runtime_error("boolean expected"));
    };
    // Simulator validation policy; native coercion and error order are unverified.
    let when_true = require_rgba_color(state, 3)?;
    let when_false = require_rgba_color(state, 4)?;
    let color = if condition { when_true } else { when_false };
    let mut sim = borrow_state_mut(state)?;
    if let Some(frame) = sim.widgets.get_mut_visual(id) {
        frame.vertex_color = Some(color);
    }
    Ok(0)
}

#[cfg(feature = "retail-12-0-0")]
fn require_rgba_color(state: &mut LuaState, index: i32) -> LuaResult<crate::widget::Color> {
    let value = stack_val(state, index);
    if !matches!(value, Val::Table(_)) {
        return Err(rilua::runtime_error("color table expected"));
    }
    let mut channels = [0.0; 4];
    for (channel, name) in channels.iter_mut().zip(["r", "g", "b", "a"]) {
        let Val::Num(number) = table_get(state, value, name) else {
            return Err(rilua::runtime_error(
                "color must contain numeric RGBA channels",
            ));
        };
        *channel = number as f32;
    }
    Ok(crate::widget::Color::new(
        channels[0],
        channels[1],
        channels[2],
        channels[3],
    ))
}

pub(super) fn get_vertex_color(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let (r, g, b, a) = borrow_state(state)?
        .widgets
        .get(id)
        .and_then(|frame| {
            let color = frame.vertex_color?;
            let alpha = if frame.widget_type == WidgetType::Texture {
                color.a * frame.alpha
            } else {
                color.a
            };
            Some((color.r as f64, color.g as f64, color.b as f64, alpha as f64))
        })
        .unwrap_or((1.0, 1.0, 1.0, 1.0));
    (r, g, b, a).into_stack(state)
}

pub(super) fn set_desaturated(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let desaturated = val_to_bool(stack_val(state, 2));
    let mut sim = borrow_state_mut(state)?;
    write_desaturated(&mut sim.widgets, id, desaturated);
    Ok(0)
}

/// Store the desaturation flag, marking the region dirty only on change.
fn write_desaturated(widgets: &mut crate::widget::WidgetRegistry, id: u64, desaturated: bool) {
    let changed = widgets
        .get(id)
        .is_some_and(|frame| frame.desaturated != desaturated);
    if changed && let Some(frame) = widgets.get_mut_visual(id) {
        frame.desaturated = desaturated;
    }
}

pub(super) fn is_desaturated(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let desaturated = borrow_state(state)?
        .widgets
        .get(id)
        .map(|frame| frame.desaturated)
        .unwrap_or(false);
    state.push(Val::Bool(desaturated));
    Ok(1)
}

pub(super) fn set_desaturation(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let desaturated = val_to_f64(stack_val(state, 2)) > 0.0;
    let mut sim = borrow_state_mut(state)?;
    write_desaturated(&mut sim.widgets, id, desaturated);
    Ok(0)
}

pub(super) fn get_desaturation(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let desaturation = if borrow_state(state)?
        .widgets
        .get(id)
        .map(|frame| frame.desaturated)
        .unwrap_or(false)
    {
        1.0
    } else {
        0.0
    };
    state.push(Val::Num(desaturation));
    Ok(1)
}

// ---------------------------------------------------------------------------
// SetCenterColor — no-op (matches master)
// ---------------------------------------------------------------------------

pub(super) fn set_center_color(state: &mut LuaState) -> LuaResult<u32> {
    let _ = frame_id_from_stack(state, 1);
    Ok(0)
}
