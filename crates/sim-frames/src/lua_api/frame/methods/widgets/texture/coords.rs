//! Blend mode, tex coords, thickness, tiling, snapping, slice, and vertex offset methods.

use super::super::shared::{bool_arg, opt_f32, opt_string, val_to_f64};
use super::atlas::resolve_texture_source_path;
use crate::lua_api::SimState;
use crate::lua_api::methods::{borrow_state, borrow_state_mut, create_string, frame_id_from_stack};
use crate::lua_bridge::{IntoStack, stack_val};
use crate::widget::Frame;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};
use sim_base::lua_api::globals::real::usage_errors::usage_error;

pub(super) fn set_blend_mode(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let Some(normalized) = read_blend_mode(state)? else {
        return Ok(0);
    };
    let blend_mode = crate::BlendMode::from_token(&normalized);
    let mut sim = borrow_state_mut(state)?;
    if let Some(frame) = sim.widgets.get_mut_visual(id) {
        frame.alpha_mode = Some(normalized);
        frame.blend_mode = blend_mode;
    }
    Ok(0)
}

fn read_blend_mode(state: &mut LuaState) -> LuaResult<Option<String>> {
    let wrath = crate::client_profile::ACTIVE == crate::client_profile::ClientProfile::Wrath;
    let mode_name = if wrath {
        crate::lua_api::wrath_arguments::convert_string(state, stack_val(state, 2))?
    } else {
        opt_string(state, 2)
    };
    let Some(mode_name) = mode_name else {
        if wrath {
            return Err(rilua::runtime_error("SetBlendMode: expected a blend token"));
        }
        return Ok(None);
    };
    let token = blend_token(&mode_name);
    if wrath && token.is_none() {
        return Err(rilua::runtime_error("SetBlendMode: invalid blend token"));
    }
    Ok(Some(token.unwrap_or("BLEND").to_string()))
}

pub(in crate::lua_api::frame::methods) fn blend_token(name: &str) -> Option<&'static str> {
    ["DISABLE", "BLEND", "ALPHAKEY", "ADD", "MOD"]
        .into_iter()
        .find(|token| token.eq_ignore_ascii_case(name))
}

pub(super) fn get_blend_mode(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let mode = borrow_state(state)?
        .widgets
        .get(id)
        .and_then(|frame| frame.alpha_mode.clone())
        .unwrap_or_else(|| "BLEND".to_string());
    let mode_val = create_string(state, &mode);
    state.push(mode_val);
    Ok(1)
}

pub(super) fn set_tex_coord(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    reject_tex_coords_under_own_mask(state, id)?;
    let coords = if crate::client_profile::ACTIVE == crate::client_profile::ClientProfile::Wrath {
        read_wrath_tex_coords(state)?
    } else {
        read_tex_coords(state)?
    };
    let mut sim = borrow_state_mut(state)?;
    let Some(frame) = sim.widgets.get_mut_visual(id) else {
        return Ok(0);
    };
    match coords.len() {
        4 => apply_rect_tex_coords(frame, [coords[0], coords[1], coords[2], coords[3]]),
        8 => apply_quad_tex_coords(
            frame,
            [
                coords[0], coords[1], coords[2], coords[3], coords[4], coords[5], coords[6],
                coords[7],
            ],
        ),
        _ => {}
    }
    Ok(0)
}

/// The check of `SetTexCoord`, before its arguments. "SetTextCoord" is the spelling of the client.
/// Clean-room answer 453, part A; "Texture" for an unnamed object is INFERRED.
fn reject_tex_coords_under_own_mask(state: &LuaState, id: u64) -> LuaResult<()> {
    let sim = borrow_state(state)?;
    if super::rotation_mask::own_mask(&sim.widgets, id).is_none() {
        return Ok(());
    }
    let name = sim.widgets.get(id).and_then(|frame| frame.name.as_deref());
    Err(rilua::runtime_error(format!(
        "{}:SetTextCoord(): Cannot set tex coords when texture has mask.",
        name.unwrap_or("Texture")
    )))
}

/// Four or eight coordinates. An argument that is not a number reads as 0.
/// VERIFIED on Retail 70688 and Forever 70707 (clean-room items 50 and 74).
/// INFERRED: five to seven arguments use the first four. UNKNOWN: the native result for zero to
/// three arguments; the model ignores the call.
fn read_tex_coords(state: &LuaState) -> LuaResult<Vec<f32>> {
    let given = state.top.saturating_sub(state.base).saturating_sub(1);
    let count = match given {
        0..=3 => 0,
        4..=7 => 4,
        _ => 8,
    };
    let coords: Vec<f32> = (2..count + 2)
        .map(|index| opt_f32(state, index).unwrap_or(0.0))
        .collect();
    reject_tex_coords_out_of_range(&coords)?;
    Ok(coords)
}

/// NaN and both infinities fail too. Native compares 32-bit floats.
fn reject_tex_coords_out_of_range(coords: &[f32]) -> LuaResult<()> {
    const ALLOWED: std::ops::RangeInclusive<f32> = -10000.0..=10000.0;
    if coords.iter().all(|coordinate| ALLOWED.contains(coordinate)) {
        return Ok(());
    }
    Err(rilua::runtime_error("TexCoord out of range"))
}

fn read_wrath_tex_coords(state: &mut LuaState) -> LuaResult<Vec<f32>> {
    const MAX_COORDINATE: f64 = 10000.0;
    let count = state.top.saturating_sub(state.base).saturating_sub(1);
    if count != 4 && count != 8 {
        return Err(rilua::runtime_error(
            "SetTexCoord: expected four or eight coordinates",
        ));
    }
    (2..=count + 1)
        .map(|index| {
            let value = crate::lua_bridge::stack_val(state, index as i32);
            let number =
                crate::lua_api::wrath_arguments::convert_number(state, value)?.unwrap_or(0.0);
            // Ordered comparisons deliberately retain NaN while rejecting infinity.
            if number < -MAX_COORDINATE || number > MAX_COORDINATE {
                return Err(rilua::runtime_error(
                    "SetTexCoord: coordinate outside allowed range",
                ));
            }
            Ok(number as f32)
        })
        .collect()
}

/// Rect form `(left, right, top, bottom)`, relative to the atlas entry if there is one.
pub(crate) fn apply_rect_tex_coords(frame: &mut crate::widget::Frame, rect: [f32; 4]) {
    frame.tex_coords = Some(rect.into());
    frame.tex_coords_quad = None;
    frame.drawn_tiles = [None; 2];
}

/// Quad form (eight floats: TLx, TLy, BLx, BLy, TRx, TRy, BRx, BRy) and its bounding box.
fn apply_quad_tex_coords(frame: &mut crate::widget::Frame, quad: [f32; 8]) {
    let left = quad[0].min(quad[2]).min(quad[4]).min(quad[6]);
    let right = quad[0].max(quad[2]).max(quad[4]).max(quad[6]);
    let top = quad[1].min(quad[3]).min(quad[5]).min(quad[7]);
    let bottom = quad[1].max(quad[3]).max(quad[5]).max(quad[7]);
    frame.tex_coords = Some((left, right, top, bottom));
    frame.tex_coords_quad = Some(quad);
    frame.drawn_tiles = [None; 2];
}

/// Store a corner tuple as `SetTexCoord` does and report whether it changed. An upright picture
/// keeps the rect form, so that a crop draws like any other cropped texture.
pub(in crate::lua_api::frame::methods::widgets) fn store_tex_coords(
    frame: &mut crate::widget::Frame,
    quad: [f32; 8],
) -> bool {
    let before = (frame.tex_coords, frame.tex_coords_quad);
    let [left, top, lower_left, bottom, right, upper_right, _, _] = quad;
    if left == lower_left && top == upper_right {
        apply_rect_tex_coords(frame, [left, right, top, bottom]);
    } else {
        apply_quad_tex_coords(frame, quad);
    }
    before != (frame.tex_coords, frame.tex_coords_quad)
}

pub(super) fn get_tex_coord(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let quad = {
        let sim = borrow_state(state)?;
        let frame = sim.widgets.get(id);
        frame.map_or(WHOLE_PICTURE, |frame| repeated_quad(&sim, frame))
    };
    for value in quad {
        state.push(Val::Num(f64::from(value)));
    }
    Ok(8)
}

const WHOLE_PICTURE: [f32; 8] = [0.0, 0.0, 0.0, 1.0, 1.0, 0.0, 1.0, 1.0];

fn stored_quad(frame: &Frame) -> [f32; 8] {
    let corners = |(left, right, top, bottom)| [left, top, left, bottom, right, top, right, bottom];
    frame
        .tex_coords_quad
        .or_else(|| frame.tex_coords.map(corners))
        .unwrap_or(WHOLE_PICTURE)
}

/// VERIFIED (answers 450, 6 and 692, F): the drawing of a repeated picture replaces each coordinate
/// of the file that is not 0 by the number of repeats.
fn repeated_quad(sim: &SimState, frame: &Frame) -> [f32; 8] {
    let mut quad = stored_quad(frame);
    if frame.drawn_tiles == [None; 2] {
        return quad;
    }
    let Some(tile) = tile_size(sim, frame) else {
        return quad;
    };
    let (left, right, top, bottom) = frame.atlas_tex_coords.unwrap_or((0.0, 1.0, 0.0, 1.0));
    let entry = [(left, right - left), (top, bottom - top)];
    for axis in 0..2 {
        let Some(drawn) = frame.drawn_tiles[axis].filter(|_| tile[axis] > 0.0) else {
            continue;
        };
        let (start, span) = entry[axis];
        for value in quad.iter_mut().skip(axis).step_by(2) {
            if start + *value * span != 0.0 {
                *value = (drawn / tile[axis] - start) / span;
            }
        }
    }
    quad
}

/// The size of one repeat: the file in whole pixels, divided by the scale of the atlas canvas.
/// INFERRED: the scale is the size of the entry in pixels by its size in units.
fn tile_size(sim: &SimState, frame: &Frame) -> Option<[f32; 2]> {
    let path = resolve_texture_source_path(frame.texture.clone(), frame.texture_file_data_id)?;
    let textures = sim.texture_manager();
    let (width, height) = textures.borrow_mut().get_or_load_texture_size(&path)?;
    let atlas = frame
        .atlas
        .as_deref()
        .and_then(crate::atlas::get_atlas_info);
    let scale = atlas
        .map(|entry| entry.info)
        .filter(|info| !info.size_is_override && info.width > 0.0 && info.height > 0.0)
        .map_or([1.0; 2], |info| {
            let (raw_width, raw_height) = info.raw_size;
            [
                raw_width as f32 / info.width,
                raw_height as f32 / info.height,
            ]
        });
    Some([
        (width as f32 / scale[0]).trunc(),
        (height as f32 / scale[1]).trunc(),
    ])
}

/// Store the drawn size of the visible repeated pictures whose layout or setting changed.
pub fn tick_drawn_tiles(state: &mut LuaState) -> LuaResult<()> {
    let mut sim = borrow_state_mut(state)?;
    for id in sim.widgets.visible_marked_tiles() {
        sim.resolve_queried_layout(id);
        sim.widgets.draw_tiles(id);
    }
    Ok(())
}

pub(super) fn reset_tex_coord(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let mut sim = borrow_state_mut(state)?;
    if let Some(frame) = sim.widgets.get_mut_visual(id) {
        frame.tex_coords = None;
        frame.tex_coords_quad = None;
        frame.drawn_tiles = [None; 2];
    }
    Ok(0)
}

pub(super) fn set_thickness(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let thickness = val_to_f64(stack_val(state, 2)) as f32;
    let mut sim = borrow_state_mut(state)?;
    if let Some(frame) = sim.widgets.get_mut_visual(id) {
        frame.line_thickness = thickness;
        // The pointer area of a Line follows its thickness; its rect does not.
        sim.queue_hit_grid_eligibility_change(id);
    }
    Ok(0)
}

pub(super) fn get_thickness(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let thickness = borrow_state(state)?
        .widgets
        .get(id)
        .map(|frame| frame.line_thickness as f64)
        .unwrap_or(1.0);
    state.push(Val::Num(thickness));
    Ok(1)
}

pub(super) fn set_hit_rect_thickness(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let thickness = val_to_f64(stack_val(state, 2)) as f32;
    let mut sim = borrow_state_mut(state)?;
    if let Some(frame) = sim.widgets.get_mut_visual(id) {
        frame.line_hit_thickness = thickness;
        sim.queue_hit_grid_eligibility_change(id);
    }
    Ok(0)
}

pub(super) fn get_hit_rect_thickness(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let thickness = borrow_state(state)?
        .widgets
        .get(id)
        .map(|frame| frame.line_hit_thickness as f64)
        .unwrap_or(0.0);
    state.push(Val::Num(thickness));
    Ok(1)
}

pub(super) fn set_horiz_tile(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let enabled = bool_arg(state, 2);
    let mut sim = borrow_state_mut(state)?;
    if let Some(frame) = sim.widgets.get_mut_visual(id) {
        frame.horiz_tile = enabled;
        if enabled {
            sim.widgets.mark_tiles(id);
        }
    }
    Ok(0)
}

pub(super) fn get_horiz_tile(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let enabled = borrow_state(state)?
        .widgets
        .get(id)
        .map(|frame| frame.horiz_tile)
        .unwrap_or(false);
    state.push(Val::Bool(enabled));
    Ok(1)
}

pub(super) fn set_vert_tile(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let enabled = bool_arg(state, 2);
    let mut sim = borrow_state_mut(state)?;
    if let Some(frame) = sim.widgets.get_mut_visual(id) {
        frame.vert_tile = enabled;
        if enabled {
            sim.widgets.mark_tiles(id);
        }
    }
    Ok(0)
}

pub(super) fn get_vert_tile(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let enabled = borrow_state(state)?
        .widgets
        .get(id)
        .map(|frame| frame.vert_tile)
        .unwrap_or(false);
    state.push(Val::Bool(enabled));
    Ok(1)
}

pub(super) fn set_texel_snapping_bias(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let bias = opt_f32(state, 2)
        .ok_or_else(|| usage_error(state, 2, "Usage: self:SetTexelSnappingBias(bias)"))?;
    let mut sim = borrow_state_mut(state)?;
    if let Some(frame) = sim.widgets.get_mut_visual(id) {
        frame.texel_snapping_bias = bias.clamp(0.0, 1.0);
    }
    Ok(0)
}

pub(super) fn get_texel_snapping_bias(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let bias = borrow_state(state)?
        .widgets
        .get(id)
        .map(|frame| frame.texel_snapping_bias)
        .unwrap_or_default();
    state.push(Val::Num(bias as f64));
    Ok(1)
}

pub(super) fn get_texture_slice_margins(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let (left, right, top, bottom) = borrow_state(state)?
        .widgets
        .get(id)
        .map(|frame| frame.texture_slice_margins)
        .unwrap_or((0.0, 0.0, 0.0, 0.0));
    (left as f64, top as f64, right as f64, bottom as f64).into_stack(state)
}

pub(super) fn get_texture_slice_mode(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let mode = borrow_state(state)?
        .widgets
        .get(id)
        .map(|frame| frame.texture_slice_mode)
        .unwrap_or_default();
    state.push(Val::Num(mode as f64));
    Ok(1)
}

pub(super) fn set_snap_to_pixel_grid(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let enabled = bool_arg(state, 2);
    let mut sim = borrow_state_mut(state)?;
    if let Some(frame) = sim.widgets.get_mut_visual(id) {
        frame.snap_to_pixel_grid = enabled;
    }
    Ok(0)
}

pub(super) fn is_snapping_to_pixel_grid(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let snapping = borrow_state(state)?
        .widgets
        .get(id)
        .map(|frame| frame.snap_to_pixel_grid)
        .unwrap_or(false);
    state.push(Val::Bool(snapping));
    Ok(1)
}

// ---------------------------------------------------------------------------
// Nine-slice setters
// ---------------------------------------------------------------------------

pub(super) fn set_texture_slice_margins(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let left = opt_f32(state, 2).unwrap_or(0.0);
    let top = opt_f32(state, 3).unwrap_or(0.0);
    let right = opt_f32(state, 4).unwrap_or(0.0);
    let bottom = opt_f32(state, 5).unwrap_or(0.0);
    let margins = (left, right, top, bottom);
    let has_margins = margins != (0.0, 0.0, 0.0, 0.0);
    let texture_source_dimensions = if has_margins {
        super::atlas::load_texture_source_dimensions(state, id)
    } else {
        None
    };
    let mut sim = borrow_state_mut(state)?;
    if let Some(frame) = sim.widgets.get_mut_visual(id) {
        frame.texture_slice_margins = (left, right, top, bottom);
        frame.texture_source_dimensions = texture_source_dimensions;
    }
    Ok(0)
}

pub(super) fn set_texture_slice_mode(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let mode = match stack_val(state, 2) {
        Val::Num(n) => n as i32,
        _ => 0,
    };
    let mut sim = borrow_state_mut(state)?;
    if let Some(frame) = sim.widgets.get_mut_visual(id) {
        frame.texture_slice_mode = mode;
    }
    Ok(0)
}

pub(super) fn clear_texture_slice(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let mut sim = borrow_state_mut(state)?;
    if let Some(frame) = sim.widgets.get_mut_visual(id) {
        frame.texture_slice_margins = (0.0, 0.0, 0.0, 0.0);
        frame.texture_slice_mode = 0;
    }
    Ok(0)
}

// ---------------------------------------------------------------------------
// Vertex offsets
// ---------------------------------------------------------------------------

pub(super) fn set_vertex_offset(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let index = match stack_val(state, 2) {
        Val::Num(n) => n as usize,
        _ => return Ok(0),
    };
    if index == 0 || index > 4 {
        return Ok(0);
    }
    let x = opt_f32(state, 3).unwrap_or(0.0);
    let y = opt_f32(state, 4).unwrap_or(0.0);
    let mut sim = borrow_state_mut(state)?;
    if let Some(frame) = sim.widgets.get_mut_visual(id) {
        let offsets = frame.vertex_offsets.get_or_insert([(0.0, 0.0); 4]);
        offsets[index - 1] = (x, y);
    }
    Ok(0)
}

pub(super) fn get_vertex_offset(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let index = match stack_val(state, 2) {
        Val::Num(n) => n as usize,
        _ => {
            state.push(Val::Num(0.0));
            state.push(Val::Num(0.0));
            return Ok(2);
        }
    };
    if index == 0 || index > 4 {
        state.push(Val::Num(0.0));
        state.push(Val::Num(0.0));
        return Ok(2);
    }
    let (x, y) = borrow_state(state)?
        .widgets
        .get(id)
        .and_then(|frame| frame.vertex_offsets)
        .map(|offsets| offsets[index - 1])
        .unwrap_or((0.0, 0.0));
    state.push(Val::Num(x as f64));
    state.push(Val::Num(y as f64));
    Ok(2)
}

pub(super) fn clear_vertex_offsets(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let mut sim = borrow_state_mut(state)?;
    if let Some(frame) = sim.widgets.get_mut_visual(id) {
        frame.vertex_offsets = None;
    }
    Ok(0)
}
