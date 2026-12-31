//! Color, vertex color, desaturation, and color-table helpers.

use super::super::super::core_state::alpha::store_region_alpha;
use super::super::shared::{
    rgba_from_stack, rgba_with_alpha_presence_from_stack, val_to_bool, val_to_f64,
};
#[cfg(any(feature = "retail-12-0-0", feature = "client-wowforever"))]
use crate::lua_api::methods::table_get;
use crate::lua_api::methods::{borrow_state, borrow_state_mut, frame_id_from_stack};
use crate::lua_bridge::{IntoStack, stack_val};
use crate::widget::{
    Color, FontProperties, Frame, VertexColor, WidgetType, decode_vertex_color_byte,
    texture_alpha_byte, texture_alpha_from_byte,
};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

pub(super) fn set_color_texture(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let Some(color) = rgba_from_stack(state, 2) else {
        return Ok(0);
    };
    let mut sim = borrow_state_mut(state)?;
    let Some(frame) = sim.widgets.get_mut_visual(id) else {
        return Ok(0);
    };
    // A color has no file size, which can be the layout size of a line.
    let had_file_size = frame.texture_source_dimensions.is_some();
    frame.color_texture = Some(color);
    clear_texture_sources(frame);
    if had_file_size {
        sim.widgets.mark_rect_dirty(id);
    }
    Ok(0)
}

fn clear_texture_sources(frame: &mut crate::widget::Frame) {
    frame.secret_texture = false;
    frame.texture = None;
    frame.texture_source_dimensions = None;
    frame.texture_file_data_id = None;
    super::atlas::drop_atlas_tiling(frame);
    frame.atlas = None;
    frame.atlas_tex_coords = None;
}

pub(in crate::lua_api::frame::methods) fn store_texture_vertex_color_bytes(
    sim: &mut crate::lua_api::SimState,
    id: u64,
    rgb: [u8; 3],
    alpha: Option<u8>,
) {
    let color = VertexColor::TextureRgb(rgb);
    let changed = sim
        .widgets
        .get(id)
        .is_some_and(|frame| frame.vertex_color != Some(color) || frame.gradient.is_some());
    if changed && let Some(frame) = sim.widgets.get_mut(id) {
        frame.vertex_color = Some(color);
        frame.gradient = None;
        sim.widgets.mark_dirty_if_drawn(id);
    }
    if let Some(alpha) = alpha {
        store_region_alpha(sim, id, texture_alpha_from_byte(alpha));
    }
}

pub(super) fn set_vertex_color(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let Some((color, has_alpha)) = rgba_with_alpha_presence_from_stack(state, 2) else {
        return Ok(0);
    };
    let mut sim = borrow_state_mut(state)?;
    let Some(frame) = sim.widgets.get(id) else {
        return Ok(0);
    };
    if frame.widget_type == WidgetType::Texture {
        let rgb = [color.r, color.g, color.b].map(texture_alpha_byte);
        let alpha = (has_alpha || frame.gradient.is_some()).then(|| texture_alpha_byte(color.a));
        store_texture_vertex_color_bytes(&mut sim, id, rgb, alpha);
    } else if frame.widget_type == WidgetType::FontString {
        let alpha = has_alpha.then_some(color.a);
        store_font_string_color(&mut sim, id, [color.r, color.g, color.b], alpha);
    } else {
        store_raw_vertex_color(&mut sim, id, color);
    }
    Ok(0)
}

/// `SetTextColor` and `SetVertexColor` of a FontString write this one color. A call without an
/// alpha keeps the old alpha.
pub(in crate::lua_api::frame::methods) fn store_font_string_color(
    sim: &mut crate::lua_api::SimState,
    id: u64,
    [r, g, b]: [f32; 3],
    alpha: Option<f32>,
) {
    let Some(frame) = sim.widgets.get_mut(id) else {
        return;
    };
    frame.own_font_property(FontProperties::TEXT_COLOR);
    let color = Color::new(r, g, b, alpha.unwrap_or(frame.text_color.a));
    if frame.text_color != color
        && let Some(frame) = sim.widgets.get_mut_visual(id)
    {
        frame.text_color = color;
    }
}

fn store_raw_vertex_color(sim: &mut crate::lua_api::SimState, id: u64, color: Color) {
    let color = VertexColor::Raw(color);
    let changed = sim
        .widgets
        .get(id)
        .is_some_and(|frame| frame.vertex_color != Some(color));
    if changed && let Some(frame) = sim.widgets.get_mut_visual(id) {
        frame.vertex_color = Some(color);
    }
}

#[cfg(any(feature = "retail-12-0-0", feature = "client-wowforever"))]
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
    let is_text = |frame: &Frame| frame.widget_type == WidgetType::FontString;
    if sim.widgets.get(id).is_some_and(is_text) {
        store_font_string_color(&mut sim, id, [color.r, color.g, color.b], Some(color.a));
    } else {
        store_raw_vertex_color(&mut sim, id, color);
    }
    Ok(0)
}

#[cfg(any(feature = "retail-12-0-0", feature = "client-wowforever"))]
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
        .map(vertex_color_values)
        .unwrap_or((1.0, 1.0, 1.0, 1.0));
    (r, g, b, a).into_stack(state)
}

fn vertex_color_values(frame: &Frame) -> (f64, f64, f64, f64) {
    if frame.gradient.is_some() {
        return (1.0, 1.0, 1.0, 1.0);
    }
    if frame.widget_type == WidgetType::FontString {
        let Color { r, g, b, a } = frame.text_color;
        return (r.into(), g.into(), b.into(), a.into());
    }
    let (rgb, alpha) = match frame.vertex_color {
        Some(VertexColor::TextureRgb(bytes)) => (bytes, frame.alpha),
        Some(VertexColor::Raw(color)) if frame.widget_type != WidgetType::Texture => {
            return (
                color.r.into(),
                color.g.into(),
                color.b.into(),
                color.a.into(),
            );
        }
        Some(VertexColor::Raw(color)) => (
            [color.r, color.g, color.b].map(texture_alpha_byte),
            frame.alpha * color.a,
        ),
        None if frame.widget_type == WidgetType::Texture => ([255; 3], frame.alpha),
        None => return (1.0, 1.0, 1.0, 1.0),
    };
    let [r, g, b] = rgb.map(decode_vertex_color_byte);
    let a = decode_vertex_color_byte(texture_alpha_byte(alpha));
    (r.into(), g.into(), b.into(), a.into())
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
