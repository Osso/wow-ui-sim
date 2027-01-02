//! `AddTexture` on Mists, Era and Anniversary: the textures `<tooltip>Texture1` to `Texture10`
//! of the tooltip template.
//!
//! Clean room answer 337: VERIFIED on Mists, INFERRED on Era and Anniversary, whose template
//! declares the same textures.

use super::super::shared::opt_f32;
use super::super::texture::apply_rect_tex_coords;
use super::attachments::{
    AttachmentSource, anchor_texture, attachment_row, set_attachment_texture_source,
    store_attachment, texture_argument,
};
use super::line_frames::{record_next_left_row, tooltip_line_frame};
use super::sizing::anchor_row_after_image;
use crate::lua_api::methods::{borrow_state, borrow_state_mut};
use crate::lua_api::tooltip::TooltipAttachment;
use crate::lua_bridge::stack_val;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};
use sim_base::lua_api::globals::real::usage_errors::usage_error;

/// A tooltip with one row takes no image.
const LEAST_ROWS: usize = 2;
const MAX_TEXTURES: usize = 10;
/// The space between the image and the text.
const GAP: f32 = 5.12;

pub(super) fn add_texture(state: &mut LuaState, tooltip_id: u64) -> LuaResult<()> {
    let Some((row, _)) = attachment_row(state, tooltip_id, LEAST_ROWS, MAX_TEXTURES)? else {
        return Ok(());
    };
    let coords = texture_coordinates(state, tooltip_id)?;
    let Some(source) = texture_argument(state) else {
        return Ok(());
    };
    attach_to_row(state, tooltip_id, row, (&source, coords))
}

/// Put the next free texture left of the text of `row`, which is not the first row.
pub(super) fn attach_to_row(
    state: &mut LuaState,
    tooltip_id: u64,
    row: usize,
    (source, coords): (&AttachmentSource, [f32; 4]),
) -> LuaResult<()> {
    let Some((_, slot)) = attachment_row(state, tooltip_id, LEAST_ROWS, MAX_TEXTURES)? else {
        return Ok(());
    };
    let Some(texture_id) = template_texture(state, tooltip_id, slot)? else {
        return Ok(());
    };
    let rows = RowsAtImage {
        previous: tooltip_line_frame(state, tooltip_id, false, row)?,
        left: tooltip_line_frame(state, tooltip_id, false, row + 1)?,
        next: record_next_left_row(state, tooltip_id, row + 2)?,
    };
    let mut sim = borrow_state_mut(state)?;
    let width = show_image(&mut sim, texture_id, source, coords);
    let attachment = image_before_text(texture_id, width);
    anchor_texture(&mut sim, &attachment, rows.left);
    let above_is_moved = last_image_is_above(&sim, tooltip_id, row);
    move_rows(&mut sim, &rows, width + GAP, above_is_moved);
    let td = sim.tooltips.entry(tooltip_id).or_default();
    if !td.attachment_texture_ids.contains(&texture_id) {
        td.attachment_texture_ids.push(texture_id);
    }
    store_attachment(&mut sim, tooltip_id, row, attachment);
    Ok(())
}

/// The left texts of the row of an image and of the rows around it.
struct RowsAtImage {
    previous: Option<u64>,
    left: Option<u64>,
    next: Option<u64>,
}

fn move_rows(
    sim: &mut crate::lua_api::state::SimState,
    rows: &RowsAtImage,
    space: f32,
    above_is_moved: bool,
) {
    let (Some(left), Some(previous)) = (rows.left, rows.previous) else {
        return;
    };
    let offset = if above_is_moved { 0.0 } else { space };
    anchor_row_after_image(sim, left, previous, offset);
    if let Some(next) = rows.next {
        anchor_row_after_image(sim, next, left, -space);
    }
}

/// The last image is on the row before `row`, so that row already has the offset. A second image
/// on one row adds it again (clean room answer 391, VERIFIED on Mists).
fn last_image_is_above(sim: &crate::lua_api::state::SimState, tooltip_id: u64, row: usize) -> bool {
    let has_image = |index: usize| {
        let line = sim
            .tooltips
            .get(&tooltip_id)
            .and_then(|td| td.lines.get(index));
        line.is_some_and(|line| !line.attachments.is_empty())
    };
    row > 0 && has_image(row - 1) && !has_image(row)
}

/// No coordinates, or all four.
fn texture_coordinates(state: &LuaState, tooltip_id: u64) -> LuaResult<[f32; 4]> {
    if matches!(stack_val(state, 3), Val::Nil) {
        return Ok([0.0, 1.0, 0.0, 1.0]);
    }
    let mut coords = [0.0; 4];
    for (index, coord) in (3..).zip(&mut coords) {
        let Some(value) = opt_f32(state, index) else {
            let usage = add_texture_usage(&*borrow_state(state)?, tooltip_id);
            return Err(usage_error(state, index, &usage));
        };
        *coord = value;
    }
    Ok(coords)
}

fn add_texture_usage(sim: &crate::lua_api::state::SimState, tooltip_id: u64) -> String {
    let name = sim
        .widgets
        .get(tooltip_id)
        .and_then(|frame| frame.name.as_deref())
        .unwrap_or("<unnamed>");
    let arguments = if crate::client_profile::ACTIVE.shares_retail_12_api() {
        "UITextureAsset [, minx, maxx, miny, maxy] or [, textureInfoTable]"
    } else {
        "\"filename\" [, minx, maxx, miny, maxy]"
    };
    format!("Usage: {name}:AddTexture({arguments})")
}

/// A tooltip without the template has no such texture.
fn template_texture(state: &LuaState, tooltip_id: u64, slot: usize) -> LuaResult<Option<u64>> {
    let sim = borrow_state(state)?;
    let tooltip = sim.widgets.get(tooltip_id);
    Ok(tooltip
        .and_then(|frame| frame.name.as_ref())
        .and_then(|name| {
            let texture_name = format!("{name}Texture{}", slot + 1);
            sim.widgets.get_id_by_name(&texture_name)
        }))
}

/// Write the file and the coordinates; the size stays. Returns the width.
fn show_image(
    sim: &mut crate::lua_api::state::SimState,
    texture_id: u64,
    source: &AttachmentSource,
    coords: [f32; 4],
) -> f32 {
    let Some(frame) = sim.widgets.get_mut_visual(texture_id) else {
        return 0.0;
    };
    set_attachment_texture_source(frame, source);
    frame.color_texture = None;
    apply_rect_tex_coords(frame, coords);
    frame.width
}

/// The image is left of the text at its top. A height of 0 keeps it out of the row height.
fn image_before_text(texture_id: u64, width: f32) -> TooltipAttachment {
    TooltipAttachment {
        texture_id,
        width,
        height: 0.0,
        vertical_offset: 0.0,
        margins: [0.0, GAP, 0.0, 0.0],
        anchor: 0,
        region: 0,
    }
}
