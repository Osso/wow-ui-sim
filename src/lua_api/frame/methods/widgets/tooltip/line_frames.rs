//! Tooltip line frame helpers.

use super::super::shared::{opt_f32, opt_string};
use super::sizing::refresh_tooltip_geometry;
use crate::lua_api::frame::methods::text_attribute_event::refresh_text_measurements;
use crate::lua_api::globals::create_frame::create_frame_instance;
use crate::lua_api::methods::{
    borrow_state, borrow_state_mut, frame_id_from_stack, frame_ref, table_get, val_to_string,
};
use crate::lua_api::tooltip::{TooltipLine, TooltipRow, TooltipTexture, rows_have_geometry};
use crate::lua_bridge::stack_val;
use crate::widget::{Color, Frame, TextJustify, TextSegment, WidgetType};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

fn tooltip_line_exists(state: &LuaState, tooltip_id: u64, line_index: usize) -> bool {
    if line_index == 0 {
        return false;
    }
    let Ok(sim) = borrow_state(state) else {
        return false;
    };
    let line_count = sim.tooltips.get(&tooltip_id).map(|td| td.lines.len());
    line_count.is_some_and(|count| line_index <= count)
}

fn tooltip_line_name(
    state: &LuaState,
    tooltip_id: u64,
    right_side: bool,
    line_index: usize,
) -> Option<String> {
    let sim = borrow_state(state).ok()?;
    let tooltip_name = sim.widgets.get(tooltip_id)?.name.as_ref()?;
    let suffix = if right_side { "Right" } else { "Left" };
    Some(format!("{tooltip_name}Text{suffix}{line_index}"))
}

pub(super) fn find_existing_tooltip_line_id(
    state: &LuaState,
    tooltip_id: u64,
    right_side: bool,
    line_index: usize,
) -> Option<u64> {
    let sim = borrow_state(state).ok()?;
    let td = sim.tooltips.get(&tooltip_id)?;
    let existing = if right_side {
        td.right_line_ids.get(line_index - 1).copied()
    } else {
        td.left_line_ids.get(line_index - 1).copied()
    };
    if let Some(id) = existing
        && sim.widgets.get(id).is_some_and(|frame| {
            frame.parent_id == Some(tooltip_id) && frame.widget_type == WidgetType::FontString
        })
    {
        return Some(id);
    }

    let name = tooltip_line_name(state, tooltip_id, right_side, line_index)?;
    let child_id = sim.widgets.get_id_by_name(&name)?;
    sim.widgets.get(child_id).and_then(|frame| {
        (frame.parent_id == Some(tooltip_id) && frame.widget_type == WidgetType::FontString)
            .then_some(child_id)
    })
}

fn ensure_tooltip_line_id(
    state: &mut LuaState,
    tooltip_id: u64,
    right_side: bool,
    line_index: usize,
) -> LuaResult<Option<u64>> {
    if !tooltip_line_exists(state, tooltip_id, line_index) {
        return Ok(None);
    }
    if let Some(existing_id) =
        find_existing_tooltip_line_id(state, tooltip_id, right_side, line_index)
    {
        record_existing_tooltip_line_id(state, tooltip_id, existing_id, right_side, line_index)?;
        return Ok(Some(existing_id));
    }
    create_tooltip_line_id(state, tooltip_id, right_side, line_index).map(Some)
}

fn record_existing_tooltip_line_id(
    state: &mut LuaState,
    tooltip_id: u64,
    line_id: u64,
    right_side: bool,
    line_index: usize,
) -> LuaResult<()> {
    let mut sim = borrow_state_mut(state)?;
    record_tooltip_line_child_id(&mut sim, tooltip_id, line_id, right_side, line_index);
    Ok(())
}

fn create_tooltip_line_id(
    state: &mut LuaState,
    tooltip_id: u64,
    right_side: bool,
    line_index: usize,
) -> LuaResult<u64> {
    let name = tooltip_line_name(state, tooltip_id, right_side, line_index);
    let child_id = create_frame_instance(
        state,
        WidgetType::FontString,
        "FontString",
        name,
        Some(tooltip_id),
        true,
        None,
    )?;
    apply_body_font_to_synthesized_line(state, tooltip_id, child_id, right_side, line_index)?;
    let mut sim = borrow_state_mut(state)?;
    configure_tooltip_line_child(&mut sim, child_id, right_side, line_index);
    record_tooltip_line_child_id(&mut sim, tooltip_id, child_id, right_side, line_index);
    Ok(child_id)
}

/// A tooltip declares two font slots: `textLeft1Font`/`textRight1Font` for row 1
/// and `textLeft2Font`/`textRight2Font` for row 2
/// (`Blizzard_SharedXML/SharedTooltipTemplates.xml` lines 12-15, applied by
/// `SharedTooltip_OnLoad`, `SharedTooltipTemplates.lua` lines 16-19). Later rows
/// have no declared font, so the synthesized FontString takes the declared body
/// font instead of the frame default. WM63 L23 section 3: row height is the
/// measured left FontString height, not a fixed font-size pair.
fn apply_body_font_to_synthesized_line(
    state: &mut LuaState,
    tooltip_id: u64,
    line_id: u64,
    right_side: bool,
    line_index: usize,
) -> LuaResult<()> {
    if line_index < 3 || !rows_have_geometry() {
        return Ok(());
    }
    let key = if right_side {
        "textRight2Font"
    } else {
        "textLeft2Font"
    };
    let font_object = declared_font_object(state, tooltip_id, key)?;
    if matches!(font_object, Val::Table(_)) {
        crate::lua_api::frame::methods::button_anchor_hierarchy::project_font_object_for_frame(
            state,
            line_id,
            font_object,
        )?;
    }
    Ok(())
}

/// Reads a font-object field of the tooltip frame, resolving a font-object name
/// through the global table the way `SetFontObject` accepts a string.
fn declared_font_object(state: &mut LuaState, tooltip_id: u64, key: &str) -> LuaResult<Val> {
    let tooltip = frame_ref(state, tooltip_id)?;
    let value = table_get(state, tooltip, key);
    let Val::Str(_) = value else {
        return Ok(value);
    };
    let Some(name) = val_to_string(state, value) else {
        return Ok(Val::Nil);
    };
    Ok(table_get(state, Val::Table(state.global), &name))
}

fn configure_tooltip_line_child(
    sim: &mut crate::lua_api::state::SimState,
    child_id: u64,
    right_side: bool,
    line_index: usize,
) {
    let Some(child) = sim.widgets.get_mut_visual(child_id) else {
        return;
    };
    child.parent_key = Some(tooltip_line_parent_key(right_side, line_index));
    child.justify_h = tooltip_line_justify(right_side);
}

fn tooltip_line_parent_key(right_side: bool, line_index: usize) -> String {
    if right_side {
        format!("TextRight{line_index}")
    } else {
        format!("TextLeft{line_index}")
    }
}

fn tooltip_line_justify(right_side: bool) -> TextJustify {
    if right_side {
        TextJustify::Right
    } else {
        TextJustify::Left
    }
}

fn record_tooltip_line_child_id(
    sim: &mut crate::lua_api::state::SimState,
    tooltip_id: u64,
    child_id: u64,
    right_side: bool,
    line_index: usize,
) {
    let td = sim.tooltips.entry(tooltip_id).or_default();
    let ids = if right_side {
        &mut td.right_line_ids
    } else {
        &mut td.left_line_ids
    };
    if ids.len() < line_index {
        ids.resize(line_index, 0);
    }
    ids[line_index - 1] = child_id;
}

/// The FontString of a row as Lua left it. Only a new FontString takes the row content.
pub(super) fn tooltip_line_frame(
    state: &mut LuaState,
    tooltip_id: u64,
    right_side: bool,
    line_index: usize,
) -> LuaResult<Option<u64>> {
    match find_existing_tooltip_line_id(state, tooltip_id, right_side, line_index) {
        Some(_) => ensure_tooltip_line_id(state, tooltip_id, right_side, line_index),
        None => sync_tooltip_line_frame(state, tooltip_id, right_side, line_index),
    }
}

/// Write the content of a row to its FontString.
pub(super) fn sync_tooltip_line_frame(
    state: &mut LuaState,
    tooltip_id: u64,
    right_side: bool,
    line_index: usize,
) -> LuaResult<Option<u64>> {
    let Some(line_id) = ensure_tooltip_line_id(state, tooltip_id, right_side, line_index)? else {
        return Ok(None);
    };
    let line = {
        let sim = borrow_state(state)?;
        sim.tooltips
            .get(&tooltip_id)
            .and_then(|td| td.lines.get(line_index - 1).cloned())
    };
    let Some(line) = line else {
        return Ok(None);
    };
    write_tooltip_line_frame(state, line_id, &line, right_side)?;
    // A FontString without a stored size takes its extent from its text, as
    // SetText does; a sole-anchor zero-size region has no valid rectangle (dd80779628).
    refresh_text_measurements(state, line_id);
    Ok(Some(line_id))
}

/// Write only the text of a left row, as `SetText` of its FontString does: the color with
/// its alpha stays (clean room answer 238: VERIFIED on Retail for `AppendText`).
pub(super) fn write_left_row_text(
    state: &mut LuaState,
    tooltip_id: u64,
    line_index: usize,
    line: &TooltipLine,
) -> LuaResult<()> {
    let Some(line_id) = tooltip_line_frame(state, tooltip_id, false, line_index)? else {
        return Ok(());
    };
    if let Some(frame) = borrow_state_mut(state)?.widgets.get_mut_visual(line_id) {
        set_row_text(frame, &line.content(false));
    }
    refresh_text_measurements(state, line_id);
    Ok(())
}

fn set_row_text(frame: &mut Frame, content: &TooltipRow<'_>) {
    frame.text = content.text.map(str::to_owned);
    frame.text_stripped = content.text.map(crate::render::strip_wow_markup);
    frame.text_segments = content.segments.to_vec();
    // A FontString without text holds no secret.
    frame.secret_text &= content.text.is_some();
}

fn write_tooltip_line_frame(
    state: &mut LuaState,
    line_id: u64,
    line: &TooltipLine,
    right_side: bool,
) -> LuaResult<()> {
    let content = line.content(right_side);
    let mut sim = borrow_state_mut(state)?;
    if let Some(frame) = sim.widgets.get_mut_visual(line_id) {
        set_row_text(frame, &content);
        if content.text.is_some() {
            frame.text_color = content.color;
        }
        if crate::client_profile::ACTIVE.is_classic() {
            frame.word_wrap = !right_side && line.wrap;
        }
        if rows_have_geometry() {
            // The next layout gives a wrapped row its width again.
            frame.width = 0.0;
        }
        if super::rows::rows_show_with_text() {
            frame.visible = frame.text.as_ref().is_some_and(|text| !text.is_empty());
        }
    }
    Ok(())
}

fn push_tooltip_line_ref(
    state: &mut LuaState,
    tooltip_id: u64,
    right_side: bool,
    line_index: usize,
) -> LuaResult<u32> {
    if line_index == 0 {
        state.push(Val::Nil);
        return Ok(1);
    }
    let line_id = if tooltip_line_exists(state, tooltip_id, line_index) {
        tooltip_line_frame(state, tooltip_id, right_side, line_index)?
    } else {
        declared_tooltip_line_id(state, tooltip_id, right_side, line_index)?
    };
    let Some(line_id) = line_id else {
        state.push(Val::Nil);
        return Ok(1);
    };
    let line_ref = frame_ref(state, line_id)?;
    state.push(line_ref);
    Ok(1)
}

fn declared_tooltip_line_id(
    state: &mut LuaState,
    tooltip_id: u64,
    right_side: bool,
    line_index: usize,
) -> LuaResult<Option<u64>> {
    let tooltip = frame_ref(state, tooltip_id)?;
    let key = tooltip_line_parent_key(right_side, line_index);
    let region = table_get(state, tooltip, &key);
    let Some(id) = crate::lua_api::methods::extract_frame_id(state, region) else {
        return Ok(None);
    };
    let sim = borrow_state(state)?;
    Ok(sim.widgets.get(id).and_then(|widget| {
        (widget.parent_id == Some(tooltip_id) && widget.widget_type == WidgetType::FontString)
            .then_some(id)
    }))
}

fn add_texture_line(
    state: &mut LuaState,
    tooltip_id: u64,
    texture: TooltipTexture,
) -> LuaResult<u32> {
    let mut sim = borrow_state_mut(state)?;
    let lines = &mut sim.tooltips.entry(tooltip_id).or_default().lines;
    lines.push(TooltipLine {
        left_text: legacy_texture_row_text(&texture),
        left_color: (1.0, 1.0, 1.0),
        left_segments: Vec::new(),
        right_text: None,
        right_color: (1.0, 1.0, 1.0),
        right_segments: Vec::new(),
        wrap: false,
        texture: Some(texture),
        inset: 0.0,
    });
    let line_index = lines.len();
    drop(sim);
    super::line_data::write_row_frames(state, tooltip_id, line_index, false)?;
    let mut sim = borrow_state_mut(state)?;
    refresh_tooltip_geometry(&mut sim, tooltip_id);
    Ok(0)
}

pub(super) fn add_texture(state: &mut LuaState) -> LuaResult<u32> {
    let tooltip_id = frame_id_from_stack(state, 1)?;
    if crate::client_profile::ACTIVE == crate::client_profile::ClientProfile::Wrath {
        return super::wrath::attach_texture(state, tooltip_id);
    }
    if native_attachments() {
        super::attachments::add_texture(state, tooltip_id)?;
        return Ok(0);
    }
    let texture = legacy_texture_source(state);
    let Some(texture) = texture else {
        return Ok(0);
    };
    add_texture_line(state, tooltip_id, texture)
}

fn legacy_texture_source(state: &LuaState) -> Option<TooltipTexture> {
    match stack_val(state, 2) {
        Val::Num(value) if value >= 0.0 => Some(TooltipTexture::FileDataId(value as u32)),
        value => {
            let text = val_to_string(state, value)?;
            if let Ok(id) = text.parse::<u32>() {
                Some(TooltipTexture::FileDataId(id))
            } else if crate::client_profile::ACTIVE
                == crate::client_profile::ClientProfile::WowForever
                && !text.trim().is_empty()
            {
                Some(TooltipTexture::Path(text))
            } else {
                None
            }
        }
    }
}

/// INFERRED Camelot presentation: preserve the separate texture-row policy,
/// using the same existing inline icon renderer as ordinary tooltip text.
fn legacy_texture_row_text(texture: &TooltipTexture) -> String {
    match texture {
        TooltipTexture::Path(path) => format!("|T{path}:{}|t", super::sizing::TEXTURE_LINE_SIZE),
        _ => String::new(),
    }
}

pub(super) fn add_atlas(state: &mut LuaState) -> LuaResult<u32> {
    let tooltip_id = frame_id_from_stack(state, 1)?;
    if native_attachments() {
        super::attachments::add_atlas(state, tooltip_id)?;
        return Ok(0);
    }
    let Some(atlas) = opt_string(state, 2) else {
        return Ok(0);
    };
    add_texture_line(state, tooltip_id, TooltipTexture::Atlas(atlas))
}

fn native_attachments() -> bool {
    matches!(
        crate::client_profile::ACTIVE,
        crate::client_profile::ClientProfile::Retail | crate::client_profile::ClientProfile::Ptr
    )
}

pub(super) fn get_left_line(state: &mut LuaState) -> LuaResult<u32> {
    let tooltip_id = frame_id_from_stack(state, 1)?;
    let line_index = opt_f32(state, 2).unwrap_or(0.0).max(0.0) as usize;
    push_tooltip_line_ref(state, tooltip_id, false, line_index)
}

pub(super) fn get_right_line(state: &mut LuaState) -> LuaResult<u32> {
    let tooltip_id = frame_id_from_stack(state, 1)?;
    let line_index = opt_f32(state, 2).unwrap_or(0.0).max(0.0) as usize;
    push_tooltip_line_ref(state, tooltip_id, true, line_index)
}

pub(super) fn table_array_get(state: &LuaState, table: Val, index: i64) -> Val {
    let Val::Table(table_ref) = table else {
        return Val::Nil;
    };
    state
        .gc
        .tables
        .get(table_ref)
        .map(|table| table.get_int(index))
        .unwrap_or(Val::Nil)
}

fn line_color_component(state: &mut LuaState, color: Val, key: &str, default: f32) -> f32 {
    match table_get(state, color, key) {
        Val::Num(value) => value as f32,
        _ => default,
    }
}

pub(super) fn normal_font_color(state: &mut LuaState) -> (f32, f32, f32) {
    let (r, g, b) = crate::lua_api::global_colors::client_color_rgb(state, "NORMAL_FONT_COLOR")
        .unwrap_or((1.0, 0.82, 0.0));
    (r as f32, g as f32, b as f32)
}

fn line_color(state: &mut LuaState, line: Val, key: &str) -> (f32, f32, f32) {
    let color = table_get(state, line, key);
    if !matches!(color, Val::Table(_)) {
        return normal_font_color(state);
    }
    (
        line_color_component(state, color, "r", 1.0),
        line_color_component(state, color, "g", 1.0),
        line_color_component(state, color, "b", 1.0),
    )
}

/// The colored pieces of supplied data. INFERRED: a piece in the color of its row has no
/// color of its own.
pub(super) fn line_color_segments(
    state: &mut LuaState,
    line: Val,
    key: &str,
    row_color: (f32, f32, f32),
) -> Vec<TextSegment> {
    let segments_table = table_get(state, line, key);
    let mut segments = Vec::new();
    let mut index = 1;

    loop {
        let segment = table_array_get(state, segments_table, index);
        if !matches!(segment, Val::Table(_)) {
            break;
        }
        let text_val = table_get(state, segment, "text");
        let text = val_to_string(state, text_val).unwrap_or_default();
        let color = line_color(state, segment, "color");
        let color = (color != row_color).then(|| Color::rgb(color.0, color.1, color.2));
        segments.push(TextSegment { text, color });
        index += 1;
    }

    segments
}

pub(super) fn tooltip_line_from_table(state: &mut LuaState, line: Val) -> Option<TooltipLine> {
    if !matches!(line, Val::Table(_)) {
        return None;
    }
    let left_text_val = table_get(state, line, "leftText");
    let right_text_val = table_get(state, line, "rightText");
    let wrap_val = table_get(state, line, "wrapText");
    let left_text = val_to_string(state, left_text_val).unwrap_or_default();
    let right_text = val_to_string(state, right_text_val);
    // A row with right text never wraps (clean room answer 336).
    let has_right_text = right_text.as_deref().is_some_and(|text| !text.is_empty());
    let wrap = matches!(wrap_val, Val::Bool(true)) && !has_right_text;
    let left_color = line_color(state, line, "leftColor");
    let right_color = line_color(state, line, "rightColor");
    let modern = crate::c_api::tooltip_data::enabled();
    let left_segments = if modern {
        super::text_markup::presentation_segments(state, &left_text)
    } else {
        line_color_segments(state, line, "leftColorSegments", left_color)
    };
    let right_segments = if modern {
        super::text_markup::presentation_segments(state, right_text.as_deref().unwrap_or(""))
    } else {
        line_color_segments(state, line, "rightColorSegments", right_color)
    };
    Some(TooltipLine {
        left_text,
        left_color,
        left_segments,
        right_text,
        right_color,
        right_segments,
        wrap,
        texture: None,
        inset: 0.0,
    })
}
