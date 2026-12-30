//! The SimpleHTML calls that take a text type. Each reads or writes one field
//! of the style of that type (clean-room answer 251).

use super::super::helpers::val_to_f32;
use super::formatting::resolve_font_object_arg;
use super::refresh_text_measurements;
use super::simple_html::with_simple_html_data_mut;
use super::style::{JustifyAxis, parse_justify_token};
use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::frame::methods::button_anchor_hierarchy::{
    FontObjectFields, read_font_object_fields, relink_font_dependent,
};
use crate::lua_api::methods::{
    borrow_state, borrow_state_mut, create_string, create_string_static, registry_table_or_create,
    table_get, table_set, val_to_string,
};
use crate::lua_api::simple_html::{TEXT_TYPES, TextStyle, text_type};
use crate::lua_bridge::stack_val;
use crate::widget::{Color, FontFlags, FontProperties};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val, runtime_error};

/// The text type of a call and the stack index of the argument after it.
/// INFERRED: Wrath uses "p" for a call without one, because its
/// ItemTextFrame.lua:23 passes only a color.
fn text_type_argument(state: &LuaState, usage: &str) -> LuaResult<(&'static str, i32)> {
    let named = val_to_string(state, stack_val(state, 2)).and_then(|name| text_type(&name));
    match named {
        Some(text_type) => Ok((text_type, 3)),
        None if ACTIVE == ClientProfile::Wrath => Ok(("p", 2)),
        None => Err(runtime_error(format!("Usage: {usage}"))),
    }
}

/// A read stores nothing: an unset text type has the default style.
fn read_style(state: &LuaState, id: u64, usage: &str) -> LuaResult<TextStyle> {
    let (text_type, _) = text_type_argument(state, usage)?;
    let sim = borrow_state(state)?;
    let style = sim
        .widgets
        .get(id)
        .and_then(|frame| frame.simple_html.as_ref())
        .and_then(|data| data.text_styles.get(text_type));
    Ok(style.cloned().unwrap_or_default())
}

fn write_style(
    state: &mut LuaState,
    id: u64,
    text_type: &'static str,
    write: impl FnOnce(&mut TextStyle),
) {
    let changed = with_simple_html_data_mut(state, id, |data| {
        let style = data.text_styles.entry(text_type).or_default();
        let before = style.clone();
        write(style);
        *style != before
    });
    if changed == Some(true) {
        refresh_text_measurements(state, id);
    }
}

/// A direct setter call: `write` sets the fields of `group`, which the linked
/// Font object no longer supplies. The other groups still follow it.
fn write_own(
    state: &mut LuaState,
    id: u64,
    text_type: &'static str,
    group: FontProperties,
    write: impl FnOnce(&mut TextStyle),
) {
    write_style(state, id, text_type, |style| {
        write(style);
        style.explicit.insert(group);
    });
}

fn color_arguments(state: &LuaState, first: i32, missing_rgb: f32) -> Color {
    let channel = |offset, missing| val_to_f32(stack_val(state, first + offset), missing);
    Color::new(
        channel(0, missing_rgb),
        channel(1, missing_rgb),
        channel(2, missing_rgb),
        channel(3, 1.0),
    )
}

fn push_color(state: &mut LuaState, color: Color) -> LuaResult<u32> {
    for channel in [color.r, color.g, color.b, color.a] {
        state.push(Val::Num(f64::from(channel)));
    }
    Ok(4)
}

pub(super) fn set_font(state: &mut LuaState, id: u64) -> LuaResult<u32> {
    let (text_type, first) =
        text_type_argument(state, "self:SetFont(textType, fontFile, height, flags)")?;
    let font = val_to_string(state, stack_val(state, first));
    let size = match stack_val(state, first + 1) {
        Val::Num(size) => Some(size as f32),
        _ => None,
    };
    let flags = val_to_string(state, stack_val(state, first + 2));
    write_own(state, id, text_type, FontProperties::FONT, |style| {
        if font.is_some() {
            style.font = font;
        }
        style.font_size = size.unwrap_or(style.font_size);
        if let Some(flags) = flags {
            style.font_flags = FontFlags::from_wow_str(&flags);
        }
    });
    Ok(0)
}

/// Without a font the result is nil, 0 and flags; that the flags are an empty
/// string is INFERRED.
pub(super) fn get_font(state: &mut LuaState, id: u64) -> LuaResult<u32> {
    let usage = "local fontFile, height, flags = self:GetFont(textType)";
    let style = read_style(state, id, usage)?;
    let (font, size, flags) = match &style.font {
        Some(font) => (
            create_string(state, font),
            style.font_size,
            style.font_flags.to_wow_string(),
        ),
        None => (Val::Nil, 0.0, String::new()),
    };
    state.push(font);
    state.push(Val::Num(f64::from(size)));
    let flags = create_string(state, &flags);
    state.push(flags);
    Ok(3)
}

pub(super) fn set_font_object(state: &mut LuaState, id: u64) -> LuaResult<u32> {
    let (text_type, first) = text_type_argument(state, "self:SetFontObject(textType, font)")?;
    let source = resolve_font_object_arg(state, stack_val(state, first))?;
    link_font_object(state, id, text_type, source)?;
    let fields = read_font_object_fields(state, source);
    write_style(state, id, text_type, |style| {
        follow_font(style, &fields);
    });
    Ok(0)
}

/// Link one text type to a Font object. The frame stays a dependent of the
/// previous Font object while another text type is linked to that one.
fn link_font_object(state: &mut LuaState, id: u64, text_type: &str, source: Val) -> LuaResult<()> {
    let store = font_object_store(state);
    let key = font_object_key(id, text_type);
    let previous = table_get(state, store, &key);
    table_set(state, store, &key, source);
    let still_linked = !linked_text_types(state, id, previous).is_empty();
    let released = if still_linked { Val::Nil } else { previous };
    relink_font_dependent(&mut *borrow_state_mut(state)?, id, released, source);
    Ok(())
}

fn linked_text_types(state: &mut LuaState, id: u64, font: Val) -> Vec<&'static str> {
    let store = font_object_store(state);
    TEXT_TYPES
        .into_iter()
        .filter(|text_type| table_get(state, store, &font_object_key(id, text_type)) == font)
        .collect()
}

/// A change of a Font object reaches the styles that are linked to it.
pub(in crate::lua_api::frame::methods) fn update_linked_styles(
    state: &mut LuaState,
    id: u64,
    font: Val,
    fields: &FontObjectFields,
) {
    for text_type in linked_text_types(state, id, font) {
        write_style(state, id, text_type, |style| {
            follow_font(style, fields);
        });
    }
}

/// The Font object of the last `SetFontObject` for the text type. UNKNOWN:
/// what the client returns when there was none; the result is nil here.
pub(super) fn get_font_object(state: &mut LuaState, id: u64) -> LuaResult<u32> {
    let (text_type, _) = text_type_argument(state, "local font = self:GetFontObject(textType)")?;
    let store = font_object_store(state);
    let font = table_get(state, store, &font_object_key(id, text_type));
    state.push(font);
    Ok(1)
}

fn font_object_store(state: &mut LuaState) -> Val {
    registry_table_or_create(state, "__simple_html_font_objects")
}

fn font_object_key(id: u64, text_type: &str) -> String {
    format!("{id}:{text_type}")
}

/// Take the groups that neither the XML nor a setter has set. Those survive
/// `SetFontObject` as on a FontString; INFERRED for SimpleHTML.
fn follow_font(style: &mut TextStyle, fields: &FontObjectFields) {
    let followed = fields.clone().only(style.explicit.complement());
    apply_font(style, &followed);
}

fn apply_font(style: &mut TextStyle, fields: &FontObjectFields) {
    if fields.font.is_some() {
        style.font.clone_from(&fields.font);
    }
    style.font_size = fields.font_size.unwrap_or(style.font_size);
    style.font_flags = fields.font_flags.unwrap_or(style.font_flags);
    style.text_color = fields.text_color.unwrap_or(style.text_color);
    style.shadow_color = fields.shadow_color.unwrap_or(style.shadow_color);
    style.shadow_offset = fields.shadow_offset.unwrap_or(style.shadow_offset);
    style.spacing = fields.spacing.unwrap_or(style.spacing);
    style.justify_h = fields.justify_h.unwrap_or(style.justify_h);
    style.justify_v = fields.justify_v.unwrap_or(style.justify_v);
    style.indented_word_wrap = fields
        .indented_word_wrap
        .unwrap_or(style.indented_word_wrap);
}

pub(super) fn set_text_color(state: &mut LuaState, id: u64) -> LuaResult<u32> {
    let usage = "self:SetTextColor(textType, colorR, colorG, colorB [, a])";
    let (text_type, first) = text_type_argument(state, usage)?;
    let color = color_arguments(state, first, 1.0);
    write_own(state, id, text_type, FontProperties::TEXT_COLOR, |style| {
        style.text_color = color
    });
    Ok(0)
}

pub(super) fn get_text_color(state: &mut LuaState, id: u64) -> LuaResult<u32> {
    let usage = "local colorR, colorG, colorB, colorA = self:GetTextColor(textType)";
    let color = read_style(state, id, usage)?.text_color;
    push_color(state, color)
}

pub(super) fn set_shadow_color(state: &mut LuaState, id: u64) -> LuaResult<u32> {
    let usage = "self:SetShadowColor(textType, colorR, colorG, colorB [, a])";
    let (text_type, first) = text_type_argument(state, usage)?;
    let color = color_arguments(state, first, 0.0);
    write_own(state, id, text_type, FontProperties::SHADOW, |style| {
        style.shadow_color = color
    });
    Ok(0)
}

pub(super) fn get_shadow_color(state: &mut LuaState, id: u64) -> LuaResult<u32> {
    let usage = "local colorR, colorG, colorB, colorA = self:GetShadowColor(textType)";
    let color = read_style(state, id, usage)?.shadow_color;
    push_color(state, color)
}

pub(super) fn set_shadow_offset(state: &mut LuaState, id: u64) -> LuaResult<u32> {
    let usage = "self:SetShadowOffset(textType, offsetX, offsetY)";
    let (text_type, first) = text_type_argument(state, usage)?;
    let x = val_to_f32(stack_val(state, first), 0.0);
    let y = val_to_f32(stack_val(state, first + 1), 0.0);
    write_own(state, id, text_type, FontProperties::SHADOW, |style| {
        style.shadow_offset = (x, y)
    });
    Ok(0)
}

pub(super) fn get_shadow_offset(state: &mut LuaState, id: u64) -> LuaResult<u32> {
    let usage = "local offsetX, offsetY = self:GetShadowOffset(textType)";
    let (x, y) = read_style(state, id, usage)?.shadow_offset;
    state.push(Val::Num(f64::from(x)));
    state.push(Val::Num(f64::from(y)));
    Ok(2)
}

pub(in crate::lua_api::frame::methods) fn set_spacing(
    state: &mut LuaState,
    id: u64,
) -> LuaResult<u32> {
    let (text_type, first) = text_type_argument(state, "self:SetSpacing(textType, spacing)")?;
    let spacing = val_to_f32(stack_val(state, first), 0.0);
    write_own(state, id, text_type, FontProperties::SPACING, |style| {
        style.spacing = spacing
    });
    Ok(0)
}

pub(in crate::lua_api::frame::methods) fn get_spacing(
    state: &mut LuaState,
    id: u64,
) -> LuaResult<u32> {
    let usage = "local spacing = self:GetSpacing(textType)";
    let spacing = read_style(state, id, usage)?.spacing;
    state.push(Val::Num(f64::from(spacing)));
    Ok(1)
}

pub(super) fn set_indented_word_wrap(state: &mut LuaState, id: u64) -> LuaResult<u32> {
    let usage = "self:SetIndentedWordWrap(textType, wordWrap)";
    let (text_type, first) = text_type_argument(state, usage)?;
    let enabled = stack_val(state, first) == Val::Bool(true);
    write_own(
        state,
        id,
        text_type,
        FontProperties::INDENTED_WORD_WRAP,
        |style| {
            style.indented_word_wrap = enabled;
        },
    );
    Ok(0)
}

pub(super) fn get_indented_word_wrap(state: &mut LuaState, id: u64) -> LuaResult<u32> {
    let usage = "local wordWrap = self:GetIndentedWordWrap(textType)";
    let enabled = read_style(state, id, usage)?.indented_word_wrap;
    state.push(Val::Bool(enabled));
    Ok(1)
}

pub(super) fn set_justify(state: &mut LuaState, id: u64, axis: JustifyAxis) -> LuaResult<u32> {
    let usage = match axis {
        JustifyAxis::Horizontal => "self:SetJustifyH(textType, justifyH)",
        JustifyAxis::Vertical => "self:SetJustifyV(textType, justifyV)",
    };
    let (text_type, first) = text_type_argument(state, usage)?;
    let name = val_to_string(state, stack_val(state, first));
    if let Some(justify) = name.as_deref().and_then(parse_justify_token) {
        let group = match axis {
            JustifyAxis::Horizontal => FontProperties::JUSTIFY_H,
            JustifyAxis::Vertical => FontProperties::JUSTIFY_V,
        };
        write_own(state, id, text_type, group, |style| match axis {
            JustifyAxis::Horizontal => style.justify_h = justify,
            JustifyAxis::Vertical => style.justify_v = justify,
        });
    }
    Ok(0)
}

pub(super) fn get_justify(state: &mut LuaState, id: u64, axis: JustifyAxis) -> LuaResult<u32> {
    let justify = match axis {
        JustifyAxis::Horizontal => {
            read_style(state, id, "local justifyH = self:GetJustifyH(textType)")?
                .justify_h
                .as_h_str()
        }
        JustifyAxis::Vertical => {
            read_style(state, id, "local justifyV = self:GetJustifyV(textType)")?
                .justify_v
                .as_v_str()
        }
    };
    let justify = create_string_static(state, justify);
    state.push(justify);
    Ok(1)
}
