use super::super::helpers::{store_simple_attribute, val_to_f32};
use super::simple_html::{
    get_simple_html_text_color, is_simple_html_frame, set_simple_html_text_color,
    with_simple_html_data_mut,
};
use super::{
    MeasurementInputChange, frame_text_scale_value, refresh_after_measurement_input_change,
};
use crate::lua_api::frame::methods::methods_helpers::{
    can_change_protected_state_for, emit_addon_action_blocked, numeric_f32,
};
use crate::lua_api::frame::methods::widgets::texture::store_font_string_color;
use crate::lua_api::methods::{
    borrow_state, borrow_state_mut, create_string, create_string_static, frame_id_from_stack,
    get_or_create_frame_fields, table_get, table_set, val_to_string,
};
use crate::lua_bridge::stack_val;
use crate::widget::{Color, FontProperties, Frame, WidgetType};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

#[derive(Copy, Clone)]
enum JustifyAxis {
    Horizontal,
    Vertical,
}

pub(crate) fn set_hyperlinks_enabled(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let enabled = matches!(stack_val(state, 2), Val::Bool(true));
    if !can_change_protected_state_for(state, id) {
        emit_addon_action_blocked(state, id, "SetHyperlinksEnabled");
        return Ok(0);
    }
    let mut sim = borrow_state_mut(state)?;
    sim.change_hit_grid_input(id, |frame| frame.hyperlinks_enabled = enabled);
    sim.widgets.mark_visual_dirty(id);
    Ok(0)
}

pub(crate) fn get_hyperlinks_enabled(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let enabled = borrow_state(state)?
        .widgets
        .get(id)
        .is_some_and(|frame| frame.hyperlinks_enabled);
    state.push(Val::Bool(enabled));
    Ok(1)
}

pub(crate) fn set_hyperlink_format(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let value = val_to_string(state, stack_val(state, 2)).unwrap_or_default();
    if with_simple_html_data_mut(state, id, |data| {
        data.hyperlink_format = value.clone();
    })
    .is_some()
    {
        return Ok(0);
    }
    let stored_value = create_string(state, &value);
    store_simple_attribute(state, id, "__hyperlink_format", stored_value)?;
    Ok(0)
}

pub(crate) fn get_hyperlink_format(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    if let Some(value) = with_simple_html_data_mut(state, id, |data| data.hyperlink_format.clone())
    {
        let format_value = create_string(state, &value);
        state.push(format_value);
        return Ok(1);
    }
    let value = borrow_state(state)?
        .widgets
        .get(id)
        .and_then(|frame| frame.attributes.get("__hyperlink_format"))
        .and_then(|value| match value {
            crate::widget::AttributeValue::String(value) => Some(value.clone()),
            _ => None,
        });
    match value {
        Some(value) => {
            let format_value = create_string(state, &value);
            state.push(format_value);
        }
        None => state.push(Val::Nil),
    }
    Ok(1)
}

pub(crate) fn set_indented_word_wrap(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    if !is_simple_html_frame(state, id) {
        let enabled = !matches!(stack_val(state, 2), Val::Nil | Val::Bool(false));
        store_indented_word_wrap(state, id, enabled)?;
        return Ok(0);
    }
    let text_type = val_to_string(state, stack_val(state, 2)).unwrap_or_default();
    let enabled = matches!(stack_val(state, 3), Val::Bool(true));
    let fields = get_or_create_frame_fields(state, id);
    let key = format!("__indented_word_wrap_{text_type}");
    table_set(state, fields, &key, Val::Bool(enabled));
    Ok(0)
}

fn store_indented_word_wrap(state: &mut LuaState, id: u64, enabled: bool) -> LuaResult<()> {
    let mut sim = borrow_state_mut(state)?;
    let Some(frame) = sim.widgets.get_mut(id) else {
        return Ok(());
    };
    frame.own_font_property(FontProperties::INDENTED_WORD_WRAP);
    // Like the other wrap flags: the drawing changes, the stored size stays.
    if frame.indented_word_wrap != enabled {
        frame.indented_word_wrap = enabled;
        sim.widgets.mark_visual_dirty(id);
    }
    Ok(())
}

pub(crate) fn get_indented_word_wrap(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    if !is_simple_html_frame(state, id) {
        let enabled = borrow_state(state)?
            .widgets
            .get(id)
            .is_some_and(|frame| frame.indented_word_wrap);
        state.push(Val::Bool(enabled));
        return Ok(1);
    }
    let text_type = val_to_string(state, stack_val(state, 2)).unwrap_or_default();
    let fields = get_or_create_frame_fields(state, id);
    let key = format!("__indented_word_wrap_{text_type}");
    let enabled = table_get(state, fields, &key) == Val::Bool(true);
    state.push(Val::Bool(enabled));
    Ok(1)
}

pub(crate) fn set_text_color(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let text_type = val_to_string(state, stack_val(state, 2)).unwrap_or_default();
    if is_simple_html_frame(state, id) {
        set_simple_html_text_color(
            state,
            id,
            text_type,
            (
                val_to_f32(stack_val(state, 3), 1.0),
                val_to_f32(stack_val(state, 4), 1.0),
                val_to_f32(stack_val(state, 5), 1.0),
                val_to_f32(stack_val(state, 6), 1.0),
            ),
        );
        return Ok(0);
    }
    let (rgb, alpha) = read_text_color(state)?;
    let mut sim = borrow_state_mut(state)?;
    let is_text = |frame: &Frame| frame.widget_type == WidgetType::FontString;
    if sim.widgets.get(id).is_some_and(is_text) {
        store_font_string_color(&mut sim, id, rgb, alpha);
        return Ok(0);
    }
    let [r, g, b] = rgb;
    let new_color = Color::new(r, g, b, alpha.unwrap_or(1.0));
    let changed = sim.widgets.get_mut(id).is_some_and(|frame| {
        frame.own_font_property(FontProperties::TEXT_COLOR);
        frame.text_color != new_color
    });
    if changed && let Some(frame) = sim.widgets.get_mut_visual(id) {
        frame.text_color = new_color;
    }
    Ok(0)
}

/// The color arguments of `SetTextColor`; no alpha means that the caller gave none. Wrath always
/// gives one (docs/specs/wrath-region-text-contracts.md, T8).
fn read_text_color(state: &mut LuaState) -> LuaResult<([f32; 3], Option<f32>)> {
    if crate::client_profile::ACTIVE == crate::client_profile::ClientProfile::Wrath {
        let [r, g, b, a] = crate::lua_api::wrath_arguments::read_text_color(state)?;
        return Ok(([r, g, b], Some(a)));
    }
    let rgb = [2, 3, 4].map(|index| val_to_f32(stack_val(state, index), 1.0));
    let alpha = match stack_val(state, 5) {
        Val::Num(alpha) => Some(alpha as f32),
        _ => None,
    };
    Ok((rgb, alpha))
}

pub(crate) fn set_fixed_color(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let fixed = matches!(stack_val(state, 2), Val::Bool(true));
    let mut sim = borrow_state_mut(state)?;
    if let Some(frame) = sim.widgets.get_mut_visual(id) {
        frame.text_color_fixed = fixed;
    }
    Ok(0)
}

#[cfg(feature = "retail-12-1-0")]
pub(crate) fn set_desaturate_embedded_textures(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let desaturate = <bool as crate::lua_bridge::FromStack>::from_stack(state, 2)?;
    let mut sim = borrow_state_mut(state)?;
    if let Some(frame) = sim.widgets.get_mut_visual(id) {
        frame.desaturate_embedded_textures = desaturate;
    }
    Ok(0)
}

pub(crate) fn get_text_color(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let text_type = val_to_string(state, stack_val(state, 2)).unwrap_or_default();
    if is_simple_html_frame(state, id)
        && let Some((r, g, b, a)) = get_simple_html_text_color(state, id, text_type)
    {
        state.push(Val::Num(r as f64));
        state.push(Val::Num(g as f64));
        state.push(Val::Num(b as f64));
        state.push(Val::Num(a as f64));
        return Ok(4);
    }
    let sim = borrow_state(state)?;
    let (r, g, b, a) = sim
        .widgets
        .get(id)
        .map(|f| {
            (
                f.text_color.r,
                f.text_color.g,
                f.text_color.b,
                f.text_color.a,
            )
        })
        .unwrap_or((1.0_f32, 1.0_f32, 1.0_f32, 1.0_f32));
    drop(sim);
    state.push(Val::Num(r as f64));
    state.push(Val::Num(g as f64));
    state.push(Val::Num(b as f64));
    state.push(Val::Num(a as f64));
    Ok(4)
}

pub(crate) fn set_shadow_color(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let r = numeric_f32(state, stack_val(state, 2)).unwrap_or(0.0);
    let g = numeric_f32(state, stack_val(state, 3)).unwrap_or(0.0);
    let b = numeric_f32(state, stack_val(state, 4)).unwrap_or(0.0);
    let a = numeric_f32(state, stack_val(state, 5)).unwrap_or(1.0);
    let new_color = crate::widget::Color::new(r, g, b, a);
    let mut sim = borrow_state_mut(state)?;
    if let Some(frame) = sim.widgets.get_mut_visual(id) {
        frame.shadow_color = new_color;
        frame.own_font_property(FontProperties::SHADOW);
    }
    Ok(0)
}

pub(crate) fn get_shadow_color(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let sim = borrow_state(state)?;
    let (r, g, b, a) = sim
        .widgets
        .get(id)
        .map(|f| {
            (
                f.shadow_color.r,
                f.shadow_color.g,
                f.shadow_color.b,
                f.shadow_color.a,
            )
        })
        .unwrap_or((0.0_f32, 0.0_f32, 0.0_f32, 1.0_f32));
    drop(sim);
    state.push(Val::Num(r as f64));
    state.push(Val::Num(g as f64));
    state.push(Val::Num(b as f64));
    state.push(Val::Num(a as f64));
    Ok(4)
}

/// A changed offset measures the text again, the same one does nothing (answer 444).
pub(crate) fn set_shadow_offset(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let x = numeric_f32(state, stack_val(state, 2)).unwrap_or(0.0);
    let y = numeric_f32(state, stack_val(state, 3)).unwrap_or(0.0);
    let mut sim = borrow_state_mut(state)?;
    let Some(frame) = sim.widgets.get_mut_visual(id) else {
        return Ok(0);
    };
    let changed = frame.shadow_offset != (x, y);
    frame.shadow_offset = (x, y);
    frame.own_font_property(FontProperties::SHADOW);
    drop(sim);
    if changed {
        refresh_after_measurement_input_change(state, id, MeasurementInputChange::FontResource);
    }
    Ok(0)
}

pub(crate) fn get_shadow_offset(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let sim = borrow_state(state)?;
    let (x, y) = sim
        .widgets
        .get(id)
        .map(|f| f.shadow_offset)
        .unwrap_or((0.0_f32, 0.0_f32));
    drop(sim);
    state.push(Val::Num(x as f64));
    state.push(Val::Num(y as f64));
    Ok(2)
}

pub(crate) fn set_justify_h(state: &mut LuaState) -> LuaResult<u32> {
    set_justify_from_stack(state, JustifyAxis::Horizontal)
}

pub(crate) fn get_justify_h(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let justify = get_justify_value(state, id, JustifyAxis::Horizontal)?;
    let justify_val = create_string_static(state, justify);
    state.push(justify_val);
    Ok(1)
}

pub(crate) fn set_justify_v(state: &mut LuaState) -> LuaResult<u32> {
    set_justify_from_stack(state, JustifyAxis::Vertical)
}

fn set_justify_from_stack(state: &mut LuaState, axis: JustifyAxis) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let justification = val_to_string(state, stack_val(state, 2));
    let wrath = crate::client_profile::ACTIVE == crate::client_profile::ClientProfile::Wrath;
    if justification.is_none() && wrath && !is_simple_html_frame(state, id) {
        return Err(rilua::runtime_error(
            "SetJustify: expected a justification token",
        ));
    }
    let Some(justification) = justification else {
        return Ok(0);
    };
    set_justify_value(state, id, &justification, axis)
}

fn justify_unknown_key(axis: JustifyAxis) -> &'static str {
    match axis {
        JustifyAxis::Horizontal => "__wrath_justify_h_unknown",
        JustifyAxis::Vertical => "__wrath_justify_v_unknown",
    }
}

fn set_justify_value(
    state: &mut LuaState,
    id: u64,
    justification: &str,
    axis: JustifyAxis,
) -> LuaResult<u32> {
    let wrath = crate::client_profile::ACTIVE == crate::client_profile::ClientProfile::Wrath
        && !is_simple_html_frame(state, id);
    let justification = if wrath {
        crate::lua_api::wrath_arguments::parse_justification(
            justification,
            matches!(axis, JustifyAxis::Horizontal),
        )?
    } else {
        justification
    };
    let Some(justify) = parse_justification(justification, wrath) else {
        return Ok(0);
    };
    let mut sim = borrow_state_mut(state)?;
    if let Some(frame) = sim.widgets.get_mut_visual(id) {
        if wrath {
            update_justify_unknown_marker(frame, axis, justification == "UNKNOWN");
        }
        apply_justification(frame, axis, justify);
    }
    Ok(0)
}

fn parse_justification(value: &str, wrath: bool) -> Option<crate::widget::TextJustify> {
    if wrath {
        Some(crate::widget::TextJustify::from_wow_str(value))
    } else {
        parse_justify_token(value)
    }
}

fn apply_justification(
    frame: &mut crate::widget::Frame,
    axis: JustifyAxis,
    justify: crate::widget::TextJustify,
) {
    match axis {
        JustifyAxis::Horizontal => {
            frame.justify_h = justify;
            frame.own_font_property(FontProperties::JUSTIFY_H);
        }
        JustifyAxis::Vertical => {
            frame.justify_v = justify;
            frame.own_font_property(FontProperties::JUSTIFY_V);
        }
    }
}

fn parse_justify_token(value: &str) -> Option<crate::widget::TextJustify> {
    use crate::widget::TextJustify;
    if value.eq_ignore_ascii_case("LEFT") || value.eq_ignore_ascii_case("TOP") {
        Some(TextJustify::Left)
    } else if value.eq_ignore_ascii_case("CENTER") || value.eq_ignore_ascii_case("MIDDLE") {
        Some(TextJustify::Center)
    } else if value.eq_ignore_ascii_case("RIGHT") || value.eq_ignore_ascii_case("BOTTOM") {
        Some(TextJustify::Right)
    } else {
        None
    }
}

fn update_justify_unknown_marker(
    frame: &mut crate::widget::Frame,
    axis: JustifyAxis,
    unknown: bool,
) {
    let key = justify_unknown_key(axis);
    if unknown {
        frame
            .attributes
            .insert(key.to_owned(), crate::widget::AttributeValue::Boolean(true));
    } else {
        frame.attributes.remove(key);
    }
}

pub(crate) fn get_justify_v(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let justify = get_justify_value(state, id, JustifyAxis::Vertical)?;
    let justify_val = create_string_static(state, justify);
    state.push(justify_val);
    Ok(1)
}

fn get_justify_value(state: &LuaState, id: u64, axis: JustifyAxis) -> LuaResult<&'static str> {
    let sim = borrow_state(state)?;
    if crate::client_profile::ACTIVE == crate::client_profile::ClientProfile::Wrath
        && sim.widgets.get(id).is_some_and(|frame| {
            frame
                .attributes
                .get(justify_unknown_key(axis))
                .is_some_and(|value| matches!(value, crate::widget::AttributeValue::Boolean(true)))
        })
    {
        return Ok("UNKNOWN");
    }
    Ok(sim
        .widgets
        .get(id)
        .map(|frame| match axis {
            JustifyAxis::Horizontal => frame.justify_h.as_h_str(),
            JustifyAxis::Vertical => frame.justify_v.as_v_str(),
        })
        .unwrap_or(match axis {
            JustifyAxis::Horizontal => "LEFT",
            JustifyAxis::Vertical => "TOP",
        }))
}

pub(crate) fn set_word_wrap(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let word_wrap = matches!(stack_val(state, 2), Val::Bool(true));
    let mut sim = borrow_state_mut(state)?;
    if let Some(frame) = sim.widgets.get_mut(id)
        && frame.word_wrap != word_wrap
    {
        frame.word_wrap = word_wrap;
        sim.widgets.mark_visual_dirty(id);
    }
    Ok(0)
}

pub(crate) fn get_max_lines(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let max_lines = borrow_state(state)?
        .widgets
        .get(id)
        .map(|frame| frame.max_lines)
        .unwrap_or(0);
    state.push(Val::Num(max_lines as f64));
    Ok(1)
}

pub(crate) fn set_max_lines(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let max_lines = match stack_val(state, 2) {
        Val::Num(value) if value >= 0.0 => value as u32,
        _ => 0,
    };
    let mut sim = borrow_state_mut(state)?;
    if let Some(frame) = sim.widgets.get_mut_visual(id) {
        frame.max_lines = max_lines;
    }
    drop(sim);
    super::refresh_unresolved_height(state, id);
    Ok(0)
}

pub(crate) fn get_word_wrap(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let word_wrap = borrow_state(state)?
        .widgets
        .get(id)
        .map(|frame| frame.word_wrap)
        .unwrap_or(true);
    state.push(Val::Bool(word_wrap));
    Ok(1)
}

pub(crate) fn can_word_wrap(state: &mut LuaState) -> LuaResult<u32> {
    let id = crate::lua_api::methods::frame_id_from_stack_reject_fully_locked_down(state, 1)?;
    let word_wrap = borrow_state(state)?
        .widgets
        .get(id)
        .map(|frame| frame.word_wrap)
        .unwrap_or(true);
    state.push(Val::Bool(word_wrap));
    Ok(1)
}

pub(crate) fn set_non_space_wrap(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let enabled = matches!(stack_val(state, 2), Val::Bool(true));
    set_wrap_attribute(state, id, "__non_space_wrap", enabled)
}

pub(crate) fn can_non_space_wrap(state: &mut LuaState) -> LuaResult<u32> {
    let id = crate::lua_api::methods::frame_id_from_stack_reject_fully_locked_down(state, 1)?;
    let enabled = read_wrap_attribute(state, id, "__non_space_wrap")?;
    state.push(Val::Bool(enabled));
    Ok(1)
}

pub(super) fn read_wrap_attribute(state: &LuaState, id: u64, name: &str) -> LuaResult<bool> {
    Ok(borrow_state(state)?
        .widgets
        .get(id)
        .and_then(|frame| frame.attributes.get(name))
        .is_some_and(|value| matches!(value, crate::widget::AttributeValue::Boolean(true))))
}

fn set_wrap_attribute(state: &mut LuaState, id: u64, name: &str, enabled: bool) -> LuaResult<u32> {
    if read_wrap_attribute(state, id, name)? != enabled {
        store_simple_attribute(state, id, name, Val::Bool(enabled))?;
        borrow_state(state)?.widgets.mark_visual_dirty(id);
    }
    Ok(0)
}

pub(crate) fn set_scale_animation_mode(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    // Simulator validation policy; native coercion is unverified.
    let mode = match stack_val(state, 2) {
        Val::Num(value) if value == 0.0 || value == 1.0 => value as u8,
        _ => {
            return Err(rilua::runtime_error(
                "FontStringScaleAnimationMode (0 or 1) expected",
            ));
        }
    };
    let mut sim = borrow_state_mut(state)?;
    let frame = sim
        .widgets
        .get_mut(id)
        .ok_or_else(|| rilua::runtime_error("FontString frame no longer exists"))?;
    frame.font_string_scale_animation_mode = mode;
    Ok(0)
}

pub(crate) fn get_scale_animation_mode(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let mode = {
        let sim = borrow_state(state)?;
        sim.widgets
            .get(id)
            .ok_or_else(|| rilua::runtime_error("FontString frame no longer exists"))?
            .font_string_scale_animation_mode
    };
    state.push(Val::Num(mode as f64));
    Ok(1)
}

/// `SetSmoothScaling`; XML `smoothScaling` calls it in every profile.
pub(crate) fn set_smooth_scaling(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let value = rilua::table_security::unwrap_secret(state, stack_val(state, 2))?;
    let Val::Bool(enabled) = value else {
        return Err(rilua::runtime_error("SetSmoothScaling requires a boolean"));
    };
    {
        let mut sim = borrow_state_mut(state)?;
        let frame = sim
            .widgets
            .get_mut_visual(id)
            .ok_or_else(|| rilua::runtime_error("FontString frame no longer exists"))?;
        frame.set_smooth_scaling(enabled);
    }
    refresh_after_measurement_input_change(state, id, MeasurementInputChange::SmoothScaling);
    Ok(0)
}

#[cfg(feature = "retail-12-0-5")]
pub(crate) fn get_smooth_scaling(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let enabled = borrow_state(state)?
        .widgets
        .get(id)
        .ok_or_else(|| rilua::runtime_error("FontString frame no longer exists"))?
        .font_string_smooth_scaling;
    state.push(Val::Bool(enabled));
    Ok(1)
}

pub(crate) fn get_text_scale(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    state.push(Val::Num(frame_text_scale_value(state, id)));
    Ok(1)
}

/// A text scale that is not above 2^-23, or that differs from the current one
/// by less than 2^-22, does nothing (clean-room answer 201).
const TEXT_SCALE_FLOOR: f64 = f32::EPSILON as f64;
const TEXT_SCALE_STEP: f64 = 2.0 * TEXT_SCALE_FLOOR;

pub(crate) fn set_text_scale(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let text_scale = match stack_val(state, 2) {
        Val::Num(value) if value > TEXT_SCALE_FLOOR => value,
        _ => return Ok(0),
    };
    let mut sim = borrow_state_mut(state)?;
    let Some(frame) = sim.widgets.get_mut(id) else {
        return Ok(0);
    };
    if (frame.text_scale - text_scale).abs() < TEXT_SCALE_STEP {
        return Ok(0);
    }
    frame.text_scale = text_scale;
    drop(sim);
    refresh_after_measurement_input_change(state, id, MeasurementInputChange::TextScale);
    Ok(0)
}
