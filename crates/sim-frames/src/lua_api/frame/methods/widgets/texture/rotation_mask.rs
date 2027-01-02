//! Rotation, mask, gradient, visuals, and sprite sheet methods.

use super::super::shared::{opt_f32, opt_string};
use super::atlas::{resolve_texture_value, texture_source_resolves};
use crate::lua_api::SimState;
use crate::lua_api::frame::methods::methods_helpers::set_all_points_anchors_pub;
use crate::lua_api::methods::{
    borrow_state, borrow_state_mut, call_function_state, create_table, frame_id_from_stack,
    get_or_create_frame_fields, table_get, table_set,
};
use crate::lua_bridge::stack_val;
use crate::widget::{
    Color, Frame, WidgetRegistry, WidgetType, texture_alpha_byte, texture_alpha_from_byte,
};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};
use sim_base::lua_api::globals::real::usage_errors::usage_error;

pub(super) fn set_rotation(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let radians = opt_f32(state, 2).unwrap_or(0.0);
    let point = normalized_rotation_point(state, stack_val(state, 3));
    let mut sim = borrow_state_mut(state)?;
    if let Some(frame) = sim.widgets.get_mut_visual(id) {
        frame.rotation = radians;
        frame.rotation_point = point;
    }
    Ok(0)
}

fn normalized_rotation_point(state: &mut LuaState, value: Val) -> (f32, f32) {
    let mut component = |key| match value {
        Val::Table(_) => match table_get(state, value, key) {
            Val::Num(number) => number as f32,
            _ => 0.5,
        },
        _ => 0.5,
    };
    (component("x"), component("y"))
}

pub(super) fn get_rotation(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let radians = borrow_state(state)?
        .widgets
        .get(id)
        .map(|frame| frame.rotation as f64)
        .unwrap_or(0.0);
    state.push(Val::Num(radians));
    Ok(1)
}

// ---------------------------------------------------------------------------
// SetMask
// ---------------------------------------------------------------------------

/// `SetMask(file)` sets the own mask of the texture; a file that does not resolve removes it. The
/// masks of `AddMaskTexture` stay (clean-room answer 453, part A).
pub(super) fn set_mask(state: &mut LuaState) -> LuaResult<u32> {
    let texture_id = frame_id_from_stack(state, 1)?;
    let file = stack_val(state, 2);
    let source = resolve_texture_value(state, file).filter(|_| !file.is_nil());
    let Some((path, file_data_id)) = source else {
        return Err(usage_error(state, 2, "Usage: self:SetMask(file)"));
    };
    let mut sim = borrow_state_mut(state)?;
    let resolves = texture_source_resolves(path.as_deref(), file_data_id, &sim);
    if let Some(old) = own_mask(&sim.widgets, texture_id) {
        sim.change_mask_textures(texture_id, |masks| masks.retain(|&mask| mask != old));
    }
    if !resolves {
        return Ok(0);
    }
    let Some(mask_id) = get_or_create_own_mask(&mut sim, texture_id) else {
        return Ok(0);
    };
    if let Some(mask) = sim.widgets.get_mut_visual(mask_id) {
        mask.texture = path;
        mask.texture_file_data_id = file_data_id;
    }
    sim.change_mask_textures(texture_id, |masks| masks.insert(0, mask_id));
    Ok(0)
}

/// The mask of `SetMask` while the texture has it.
pub(super) fn own_mask(widgets: &WidgetRegistry, texture_id: u64) -> Option<u64> {
    let texture = widgets.get(texture_id)?;
    texture
        .own_mask
        .filter(|mask| texture.mask_textures.contains(mask))
}

fn get_or_create_own_mask(sim: &mut SimState, texture_id: u64) -> Option<u64> {
    let texture = sim.widgets.get(texture_id)?;
    if texture.own_mask.is_some() {
        return texture.own_mask;
    }
    let parent_id = texture.parent_id?;
    let mut mask = Frame::new(WidgetType::Texture, None, Some(parent_id));
    mask.is_mask = true;
    mask.object_type_name = Some("MaskTexture".to_string());
    set_all_points_anchors_pub(&mut mask, texture_id);
    let mask_id = mask.id;
    sim.widgets.register(mask);
    sim.widgets.add_child(parent_id, mask_id);
    sim.widgets.reindex_anchor_dependents_for_frame(mask_id);
    sim.widgets.mark_rect_dirty(mask_id);
    sim.widgets.get_mut(texture_id)?.own_mask = Some(mask_id);
    Some(mask_id)
}

// ---------------------------------------------------------------------------
// SetGradient
// ---------------------------------------------------------------------------

pub(super) fn set_gradient(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let orientation = opt_string(state, 2).unwrap_or_else(|| "VERTICAL".to_string());
    let vertical = orientation.to_ascii_uppercase() != "HORIZONTAL";
    let min_val = stack_val(state, 3);
    let max_val = stack_val(state, 4);
    let min_color = parse_gradient_color(state, min_val)?;
    let max_color = parse_gradient_color(state, max_val)?;
    let mut sim = borrow_state_mut(state)?;
    if let Some(frame) = sim.widgets.get_mut_visual(id) {
        frame.gradient = Some(crate::widget::Gradient {
            vertical,
            min_color,
            max_color,
        });
        // The gradient takes the place of the vertex color (INFERRED: wowless `uiobjects.lua`).
        frame.vertex_color = None;
    }
    Ok(0)
}

fn parse_gradient_color(state: &mut LuaState, value: Val) -> LuaResult<Color> {
    let mut channels = [0.0, 0.0, 0.0, 1.0];
    let bound = f64::from(f32::MAX);
    for (key, channel) in ["r", "g", "b", "a"].into_iter().zip(&mut channels) {
        if let Val::Num(number) = table_get(state, value, key) {
            if !(-bound..=bound).contains(&number) {
                return Err(rilua::runtime_error(
                    "SetGradient requires finite float32 color channels",
                ));
            }
            *channel = number as f32;
        }
    }
    let [r, g, b, a] = channels;
    Ok(Color::new(
        r,
        g,
        b,
        texture_alpha_from_byte(texture_alpha_byte(a)),
    ))
}

// ---------------------------------------------------------------------------
// SetVisuals — no-op (matches master)
// ---------------------------------------------------------------------------

pub(super) fn set_visuals(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let fields = get_or_create_frame_fields(state, id);
    let override_fn = table_get(state, fields, "SetVisuals");
    if matches!(override_fn, Val::Function(_)) {
        let arg_count = state.top.saturating_sub(state.base) as i32;
        let args: Vec<Val> = (1..=arg_count)
            .map(|index| stack_val(state, index))
            .collect();
        let _ = call_function_state(state, override_fn, &args)?;
        return Ok(0);
    }
    let visual_args = create_table(state);
    if let Val::Table(table_ref) = visual_args {
        let arg_count = state.top.saturating_sub(state.base) as i32;
        let values: Vec<Val> = (2..=arg_count)
            .map(|index| stack_val(state, index))
            .collect();
        if let Some(table) = state.gc.tables.get_mut(table_ref) {
            for (offset, value) in values.into_iter().enumerate() {
                let key = (offset + 1) as f64;
                let _ = table.raw_set(Val::Num(key), value, &state.gc.string_arena);
            }
        }
        state.gc.barrier_back(table_ref);
    }
    table_set(state, fields, "visualArgs", visual_args);
    Ok(0)
}

// ---------------------------------------------------------------------------
// SetSpriteSheetCell — bounded, one-based row-major normalized UV mapping
// ---------------------------------------------------------------------------

fn positive_sprite_integer(value: Val, name: &str) -> LuaResult<f64> {
    match value {
        Val::Num(number) if number.is_finite() && number > 0.0 && number.fract() == 0.0 => {
            Ok(number)
        }
        _ => Err(rilua::runtime_error(&format!(
            "SetSpriteSheetCell: {name} must be a finite positive integer"
        ))),
    }
}

fn read_sprite_sheet_rect(state: &LuaState) -> LuaResult<[f32; 4]> {
    if !matches!(stack_val(state, 5), Val::Nil) || !matches!(stack_val(state, 6), Val::Nil) {
        return Err(rilua::runtime_error(
            "SetSpriteSheetCell: nonnil cellWidth/cellHeight are unmodeled",
        ));
    }
    let cell = positive_sprite_integer(stack_val(state, 2), "cell")?;
    let rows = positive_sprite_integer(stack_val(state, 3), "numRows")?;
    let columns = positive_sprite_integer(stack_val(state, 4), "numColumns")?;
    if cell > rows * columns {
        return Err(rilua::runtime_error(
            "SetSpriteSheetCell: cell exceeds grid",
        ));
    }
    let remainder = cell % columns;
    let column_end = if remainder == 0.0 { columns } else { remainder };
    let row_end = (cell / columns).ceil();
    Ok([
        ((column_end - 1.0) / columns) as f32,
        (column_end / columns) as f32,
        ((row_end - 1.0) / rows) as f32,
        (row_end / rows) as f32,
    ])
}

pub(super) fn set_sprite_sheet_cell(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let rect = read_sprite_sheet_rect(state)?;
    let mut sim = borrow_state_mut(state)?;
    if let Some(frame) = sim.widgets.get_mut_visual(id) {
        super::coords::apply_rect_tex_coords(frame, rect);
    }
    Ok(0)
}
