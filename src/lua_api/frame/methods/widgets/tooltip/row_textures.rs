//! The pictures of socket lines, and the ten named textures of a Wrath tooltip
//! (`<tooltip>Texture1` to `10`), each left of one row (tooltip-addtexture-12340).
//! Mists: clean room answer 388, D. Era and Anniversary are INFERRED. These three clients use
//! the textures of [`template_textures`].

use super::super::texture::resolve_texture_value;
use super::attachments::AttachmentSource;
use super::content::row_from_table;
use super::line_frames::{table_array_get, tooltip_line_frame};
use super::sizing::size_wrath_tooltip_on_show;
use super::template_textures;
use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::methods::{
    borrow_state, borrow_state_mut, create_string, table_get, val_to_string,
};
use crate::lua_api::state::SimState;
use crate::widget::{Anchor, AnchorPoint};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

const MAX_TEXTURES: usize = 10;
const ROW_GAP: f32 = 2.0;
const LINE_TYPE_GEM_SOCKET: f64 = 3.0;

/// What a slot shows, and the part of the picture (left, right, top, bottom).
pub(super) struct RowPicture {
    pub path: Option<String>,
    pub file_data_id: Option<i64>,
    pub uv: (f32, f32, f32, f32),
}

struct RowSlot {
    row: usize,
    texture: u64,
    /// The row before has a picture too, so it is moved already.
    adjacent: bool,
}

/// The clients whose stock UI has no rule for the picture of a socket line
/// (`TooltipDataRules.lua` loads for `mainline` only).
fn client_draws_socket_pictures() -> bool {
    ACTIVE == ClientProfile::Wrath || ACTIVE.follows_mists_tooltip_rules()
}

/// Put the picture of each socket line of the payload on its row.
pub(super) fn attach_socket_pictures(
    state: &mut LuaState,
    tooltip_id: u64,
    tooltip: Val,
) -> LuaResult<()> {
    if !client_draws_socket_pictures() {
        return Ok(());
    }
    let lines = table_get(state, tooltip, "lines");
    let (payload_rows, pictures) = socket_pictures(state, lines);
    if pictures.is_empty() {
        return Ok(());
    }
    // A heading can stand above the rows of the payload.
    let rows = borrow_state(state)?
        .tooltips
        .get(&tooltip_id)
        .map_or(0, |td| td.lines.len());
    let first = rows.saturating_sub(payload_rows);
    for (row, picture) in pictures {
        attach_picture(state, tooltip_id, first + row, picture)?;
    }
    if ACTIVE == ClientProfile::Wrath {
        let mut sim = borrow_state_mut(state)?;
        size_wrath_tooltip_on_show(&mut sim, tooltip_id);
    }
    Ok(())
}

/// The number of rows of the payload, and the picture of each socket row.
fn socket_pictures(state: &mut LuaState, lines: Val) -> (usize, Vec<(usize, RowPicture)>) {
    let mut rows = 0;
    let mut pictures = Vec::new();
    for index in 1.. {
        let line = table_array_get(state, lines, index);
        if !matches!(line, Val::Table(_)) {
            break;
        }
        if row_from_table(state, line).is_none() {
            continue;
        }
        if table_get(state, line, "type") == Val::Num(LINE_TYPE_GEM_SOCKET) {
            pictures.extend(socket_picture(state, line).map(|picture| (rows, picture)));
        }
        rows += 1;
    }
    (rows, pictures)
}

fn attach_picture(
    state: &mut LuaState,
    tooltip_id: u64,
    row: usize,
    picture: RowPicture,
) -> LuaResult<()> {
    if ACTIVE == ClientProfile::Wrath {
        return attach_to_row(state, tooltip_id, row, picture);
    }
    let source = AttachmentSource::Texture {
        path: picture.path,
        file_data_id: picture.file_data_id,
    };
    let (left, right, top, bottom) = picture.uv;
    let coords = [left, right, top, bottom];
    template_textures::attach_to_row(state, tooltip_id, row, (&source, coords))
}

fn socket_picture(state: &mut LuaState, line: Val) -> Option<RowPicture> {
    let mut source = table_get(state, line, "gemIcon");
    if source.is_nil() {
        let kind = table_get(state, line, "socketType");
        let kind = val_to_string(state, kind)?;
        let path = format!("Interface\\ItemSocketingFrame\\UI-EmptySocket-{kind}");
        source = create_string(state, &path);
    }
    let (path, file_data_id) = resolve_texture_value(state, source)?;
    Some(RowPicture {
        path,
        file_data_id,
        uv: (0.0, 1.0, 0.0, 1.0),
    })
}

/// Wrath. Nothing happens in the first row, or when all ten textures are in use.
pub(super) fn attach_to_row(
    state: &mut LuaState,
    tooltip_id: u64,
    row: usize,
    picture: RowPicture,
) -> LuaResult<()> {
    let Some(slot) = find_slot(state, tooltip_id, row)? else {
        return Ok(());
    };
    let Some(left_id) = tooltip_line_frame(state, tooltip_id, false, row + 1)? else {
        return Ok(());
    };
    let mut sim = borrow_state_mut(state)?;
    let texture = slot.texture;
    show_picture(&mut sim, texture, picture);
    anchor_attachment(&mut sim, tooltip_id, left_id, slot);
    let tooltip = sim.tooltips.entry(tooltip_id).or_default();
    tooltip.row_textures.push((row, texture));
    Ok(())
}

fn find_slot(state: &LuaState, tooltip_id: u64, row: usize) -> LuaResult<Option<RowSlot>> {
    let sim = borrow_state(state)?;
    let Some(td) = sim.tooltips.get(&tooltip_id) else {
        return Ok(None);
    };
    if row == 0 || row >= td.lines.len() || td.row_textures.len() >= MAX_TEXTURES {
        return Ok(None);
    }
    let Some(name) = sim.widgets.get(tooltip_id).and_then(|f| f.name.as_ref()) else {
        return Ok(None);
    };
    let slot_name = format!("{name}Texture{}", td.row_textures.len() + 1);
    let adjacent = td
        .row_textures
        .last()
        .is_some_and(|&(previous, _)| previous + 1 == row);
    let texture = sim.widgets.get_id_by_name(&slot_name);
    Ok(texture.map(|texture| RowSlot {
        row,
        texture,
        adjacent,
    }))
}

fn show_picture(sim: &mut SimState, id: u64, picture: RowPicture) {
    if let Some(frame) = sim.widgets.get_mut_visual(id) {
        frame.texture = picture.path.filter(|name| !name.is_empty());
        frame.texture_file_data_id = picture.file_data_id;
        frame.atlas = None;
        frame.color_texture = None;
        frame.atlas_tex_coords = None;
        frame.tex_coords = Some(picture.uv);
        frame.tex_coords_quad = None;
        frame.visible = true;
    }
}

/// INFERRED: the pictures go with their rows, and the moved text goes back.
pub(super) fn release_row_textures(sim: &mut SimState, tooltip_id: u64) {
    let Some(td) = sim.tooltips.get_mut(&tooltip_id) else {
        return;
    };
    let lefts = td.left_line_ids.clone();
    for (row, texture) in std::mem::take(&mut td.row_textures) {
        if let Some(frame) = sim.widgets.get_mut_visual(texture) {
            frame.visible = false;
        }
        for pair in lefts.windows(2).skip(row - 1).take(2) {
            anchor_below(sim, pair[1], pair[0], 0.0);
        }
    }
}

fn anchor_attachment(sim: &mut SimState, tooltip: u64, left: u64, slot: RowSlot) {
    let RowSlot {
        row,
        texture,
        adjacent,
    } = slot;
    let width = sim.widgets.get(texture).map_or(0.0, |frame| frame.width);
    let gap = crate::lua_api::tooltip::wrath_texture_gap(sim.screen_width, sim.screen_height);
    let previous = sim
        .tooltips
        .get(&tooltip)
        .and_then(|td| td.left_line_ids.get(row - 1))
        .copied();
    if let Some(previous) = previous {
        let offset = if adjacent { 0.0 } else { width + gap };
        anchor_below(sim, left, previous, offset);
    }
    replace_anchor(
        sim,
        texture,
        left,
        (AnchorPoint::TopRight, AnchorPoint::TopLeft),
        (-gap, 0.0),
    );
    let next = sim
        .widgets
        .get(tooltip)
        .and_then(|frame| frame.name.as_ref())
        .and_then(|name| {
            sim.widgets
                .get_id_by_name(&format!("{name}TextLeft{}", row + 2))
        });
    if let Some(next) = next {
        anchor_below(sim, next, left, -(width + gap));
    }
}

fn anchor_below(sim: &mut SimState, id: u64, previous: u64, x: f32) {
    replace_anchor(
        sim,
        id,
        previous,
        (AnchorPoint::TopLeft, AnchorPoint::BottomLeft),
        (x, -ROW_GAP),
    );
}

fn replace_anchor(
    sim: &mut SimState,
    id: u64,
    relative: u64,
    points: (AnchorPoint, AnchorPoint),
    offset: (f32, f32),
) {
    sim.widgets.remove_all_anchor_dependents_for(id);
    if let Some(frame) = sim.widgets.get_mut_visual(id) {
        frame.anchors = vec![Anchor {
            point: points.0,
            relative_to_id: Some(relative as usize),
            relative_point: points.1,
            x_offset: offset.0,
            y_offset: offset.1,
        }];
    }
    sim.widgets.add_anchor_dependent(relative, id);
    sim.widgets.mark_rect_dirty(id);
}
