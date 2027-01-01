//! The letters of a FontString by place (`SimpleFontStringAPIDocumentation.lua`). The stock
//! `ScrollingMessageFrame` selects chat text with them.
//!
//! An index is a one-based byte of the text with its escapes: the stock code gives it to
//! `string.sub`. INFERRED: the letter under the point, or the place after the last letter.
//! An inline icon has no width here.

use super::{
    constrained_text_width, frame_text_measurement, frame_text_scale_value, state_fonts,
    string_height_terms,
};
use crate::c_api::helpers::usage_number;
use crate::lua_api::frame::methods::secret_origin::require_text_readable;
use crate::lua_api::methods::{
    borrow_state, create_table, create_table_with_fields, frame_id_from_stack, table_set_num,
};
use crate::lua_api::rect_geometry::resolve_queryable_rect;
use crate::render::editbox_layout::letters::{letter_areas, letter_at};
use crate::render::editbox_layout::{EditBoxLayoutRequest, SelectionRect};
use crate::render::font::WowFontSystem;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

/// The rectangle of the FontString in its own units, and its text scale.
struct TextBox {
    left: f32,
    bottom: f32,
    width: f32,
    height: f32,
    text_scale: f32,
}

/// The colors of the escapes are read at each drawing, so nothing waits for an update.
pub(crate) fn on_colors_updated(state: &mut LuaState) -> LuaResult<u32> {
    frame_id_from_stack(state, 1)?;
    Ok(0)
}

pub(crate) fn find_character_index_at_coordinate(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let usage = "Usage: local characterIndex, inside = self:FindCharacterIndexAtCoordinate(x, y)";
    let x = usage_number(state, 2, usage)? as f32;
    let y = usage_number(state, 3, usage)? as f32;
    let Some(area) = readable_text_box(state, id)? else {
        return Ok(0);
    };
    let point = (
        (x - area.left) / area.text_scale,
        (area.bottom + area.height - y) / area.text_scale,
    );
    let place = with_text_layout(state, id, &area, |fonts, request| {
        letter_at(fonts, request, point)
    })?;
    let Some(place) = place else {
        return Ok(0);
    };
    state.push(Val::Num((place.byte + 1) as f64));
    state.push(Val::Bool(place.inside));
    Ok(2)
}

pub(crate) fn calculate_screen_area_from_character_span(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let usage =
        "Usage: local areas = self:CalculateScreenAreaFromCharacterSpan(leftIndex, rightIndex)";
    let left = usage_number(state, 2, usage)?.trunc();
    let right = usage_number(state, 3, usage)?.trunc();
    let byte = |index: f64| index as usize - 1;
    let areas = match readable_text_box(state, id)? {
        Some(area) if (1.0..=right).contains(&left) => {
            with_text_layout(state, id, &area, |fonts, request| {
                letter_areas(fonts, request, byte(left)..byte(right))
            })?
            .filter(|rects| !rects.is_empty())
            .map(|rects| areas_table(state, &area, &rects))
        }
        _ => None,
    };
    state.push(areas.unwrap_or(Val::Nil));
    Ok(1)
}

/// Each area is relative to the bottom left corner of the FontString.
fn areas_table(state: &mut LuaState, area: &TextBox, rects: &[SelectionRect]) -> Val {
    let list = create_table(state);
    let Val::Table(list_ref) = list else {
        return Val::Nil;
    };
    for (index, rect) in rects.iter().enumerate() {
        let units = |value: f32| Val::Num(f64::from(value * area.text_scale));
        let bottom = area.height - (rect.y + rect.height) * area.text_scale;
        let fields = [
            ("left", units(rect.x)),
            ("bottom", Val::Num(f64::from(bottom))),
            ("width", units(rect.width)),
            ("height", units(rect.height)),
        ];
        let entry = create_table_with_fields(state, &fields);
        table_set_num(state, list_ref, (index + 1) as f64, entry);
    }
    list
}

fn readable_text_box(state: &mut LuaState, id: u64) -> LuaResult<Option<TextBox>> {
    require_text_readable(state, id)?;
    let Some((rect, scale, screen_height)) = resolve_queryable_rect(state, id)? else {
        return Ok(None);
    };
    Ok(Some(TextBox {
        left: rect.x / scale,
        bottom: (screen_height - rect.y - rect.height) / scale,
        width: rect.width / scale,
        height: rect.height / scale,
        text_scale: (frame_text_scale_value(state, id) as f32).max(f32::MIN_POSITIVE),
    }))
}

/// `None` without fonts or text. The layout is in units before the text scale.
fn with_text_layout<R>(
    state: &LuaState,
    id: u64,
    area: &TextBox,
    read: impl FnOnce(&mut WowFontSystem, &EditBoxLayoutRequest<'_>) -> Option<R>,
) -> LuaResult<Option<R>> {
    let Some(fonts) = state_fonts(state) else {
        return Ok(None);
    };
    let source = frame_text_measurement(state, id);
    let sim = borrow_state(state)?;
    let Some(frame) = sim.widgets.get(id) else {
        return Ok(None);
    };
    let Some(text) = frame.text.as_deref().filter(|text| !text.is_empty()) else {
        return Ok(None);
    };
    let request = EditBoxLayoutRequest {
        text,
        face: source.face(),
        content_width: area.width / area.text_scale,
        content_height: area.height / area.text_scale,
        word_wrap: frame.word_wrap && constrained_text_width(&sim, frame).is_some(),
        line_spacing: string_height_terms(frame).0,
        justify_h: frame.justify_h,
        justify_v: frame.justify_v,
        cursor_scalar: 0,
    };
    Ok(read(&mut fonts.borrow_mut(), &request))
}
