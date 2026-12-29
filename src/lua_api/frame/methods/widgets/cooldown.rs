//! Cooldown widget methods.

#[cfg(feature = "retail-12-0-5")]
mod countdown_formatter;
#[cfg(feature = "retail-12-0-5")]
pub(crate) use countdown_formatter::tick_countdown_formatters;
mod timing;
pub(crate) use timing::tick_cooldowns;
use timing::{
    BLING_SECONDS, Timing, clamp_start, clear_widget, keep_secret_mark, set_timing, start_now,
};

use super::shared::{animation_group_id_for_frame, opt_string, val_to_bool, val_to_f64};
use crate::c_api::number_argument::{NumberKind, checked_number};
use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::frame::methods::methods_helpers::{
    can_change_protected_state_for, emit_addon_action_blocked,
};
use crate::lua_api::frame::methods::secret_origin::{require_readable, require_timing_readable};
use crate::lua_api::globals::lua_duration_object::{
    duration_has_secret_values, is_duration_object, read_cooldown_widget_timing,
};
use crate::lua_api::globals::real::stdlib_arguments::{coerce_number, usage_error};
use crate::lua_api::methods::{
    borrow_state, borrow_state_mut, call_function_state, create_string, frame_id_from_stack,
    frame_ref, sync_child_to_rilua, table_get,
};
use crate::lua_bridge::{IntoStack, stack_val, table_set_rust_fn};
use rilua::vm::gc::arena::GcRef;
use rilua::vm::state::LuaState;
use rilua::vm::table::Table;
use rilua::{LuaResult, Val};

// R88h198: these native setters show an active timer and hide the child on Clear. Wrath shows and
// hides the widget in Lua. See `docs/specs/toy-cooldown-visibility.md`.
const UPDATE_COOLDOWN_VISIBILITY: bool = !matches!(ACTIVE, ClientProfile::Wrath);

const SET_COOLDOWN_USAGE: &str = "Usage: self:SetCooldown(start, duration [, modRate])";
const SET_COOLDOWN_UNIX_USAGE: &str = "Usage: self:SetCooldownUNIX(start, duration [, modRate])";

#[cfg(feature = "retail-12-0-5")]
const FORMATTER_ROOTS: &str = "__cooldown_countdown_formatter_roots";

#[cfg(feature = "retail-12-0-5")]
fn set_countdown_formatter(state: &mut LuaState) -> LuaResult<u32> {
    use crate::lua_api::globals::lua_duration_object::formatting::identify_formatter;
    use crate::lua_api::methods::{create_table, registry_get, registry_set, table_set};

    let id = frame_id_from_stack(state, 1)?;
    // AllowedWhenUntainted: authenticated secret unwrap enforces caller security.
    let formatter = rilua::table_security::unwrap_secret(state, stack_val(state, 2))?;
    if formatter != Val::Nil {
        identify_formatter(state, formatter)?;
    }
    // Validate before touching either attachment or its GC root. Private roots
    // cannot be replaced through addon frame fields or formatter method overrides.
    let mut roots = registry_get(state, FORMATTER_ROOTS);
    if roots == Val::Nil {
        roots = create_table(state);
        registry_set(state, FORMATTER_ROOTS, roots);
    }
    table_set(state, roots, &id.to_string(), formatter);
    if let Some(frame) = borrow_state_mut(state)?.widgets.get_mut_visual(id) {
        frame.cooldown_has_countdown_formatter = formatter != Val::Nil;
        frame.cooldown_formatted_countdown_text = None;
    }
    Ok(0)
}

#[cfg(feature = "retail-12-0-5")]
fn get_countdown_formatter(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let roots = crate::lua_api::methods::registry_get(state, FORMATTER_ROOTS);
    let formatter = table_get(state, roots, &id.to_string());
    state.push(formatter);
    Ok(1)
}

fn clear_cooldown_timing(frame: &mut crate::widget::Frame) {
    frame.secret_timing = false;
    frame.cooldown_unix = false;
    frame.cooldown_start = 0.0;
    frame.cooldown_duration = 0.0;
    frame.cooldown_display_duration_ms = 0.0;
    frame.cooldown_mod_rate = 1.0;
    frame.cooldown_bling_end = None;
}

fn font_object_from_arg(state: &mut LuaState, arg_index: i32) -> Option<Val> {
    match stack_val(state, arg_index) {
        table @ Val::Table(_) => Some(table),
        Val::Str(_) => {
            let name = opt_string(state, arg_index)?;
            Some(table_get(state, Val::Table(state.global), &name))
        }
        _ => None,
    }
}

fn font_field_string(
    state: &mut LuaState,
    table: Val,
    primary: &str,
    fallback: &str,
) -> Option<String> {
    let primary_value = table_get(state, table, primary);
    let value = match primary_value {
        Val::Str(_) => primary_value,
        _ => table_get(state, table, fallback),
    };
    crate::lua_api::methods::val_to_string(state, value)
}

fn font_field_number(
    state: &mut LuaState,
    table: Val,
    primary: &str,
    fallback: &str,
) -> Option<f64> {
    match table_get(state, table, primary) {
        Val::Num(value) => Some(value),
        _ => match table_get(state, table, fallback) {
            Val::Num(value) => Some(value),
            _ => None,
        },
    }
}

/// A region that draws one part of a Cooldown in OVERLAY (clean-room answer 209).
fn new_part_region(
    sim: &mut crate::lua_api::SimState,
    cooldown: u64,
    widget_type: crate::widget::WidgetType,
) -> u64 {
    let mut region = crate::widget::Frame::new(widget_type, None, Some(cooldown));
    region.object_type_name = Some(format!("{widget_type:?}"));
    region.draw_layer = crate::widget::DrawLayer::Overlay;
    let id = region.id;
    sim.widgets.register(region);
    sim.widgets.add_child(cooldown, id);
    sim.invalidate_strata_buckets();
    id
}

/// Create the region of an edge that draws. A Cooldown with only an edge texture, as
/// `CooldownFrameTemplate` gives it, needs none.
pub(crate) fn ensure_edge_region(sim: &mut crate::lua_api::SimState, cooldown: u64) {
    let needs_region = sim.widgets.get(cooldown).is_some_and(|frame| {
        frame.cooldown_draw_edge
            && frame.cooldown_edge_texture.is_some()
            && frame.cooldown_edge_region_id.is_none()
    });
    if !needs_region {
        return;
    }
    let region = new_part_region(sim, cooldown, crate::widget::WidgetType::Texture);
    if let Some(frame) = sim.widgets.get_mut_visual(cooldown) {
        frame.cooldown_edge_region_id = Some(region);
    }
}

fn ensure_countdown_font_string(state: &mut LuaState, parent_id: u64) -> Option<u64> {
    if let Ok(sim) = borrow_state(state)
        && let Some(existing) = sim
            .widgets
            .get(parent_id)
            .and_then(|frame| frame.cooldown_countdown_font_string_id)
    {
        return Some(existing);
    }

    let child_id = {
        let mut sim = borrow_state_mut(state).ok()?;
        let child_id = new_part_region(&mut sim, parent_id, crate::widget::WidgetType::FontString);
        if let Some(parent) = sim.widgets.get_mut_visual(parent_id) {
            parent.cooldown_countdown_font_string_id = Some(child_id);
        }
        child_id
    };
    let _ = sync_child_to_rilua(state, parent_id, "Countdown", child_id);
    Some(child_id)
}

/// The start or the duration of `SetCooldown`: every bad value gives the usage alone (answer 350).
fn read_cooldown_seconds(state: &LuaState, index: i32) -> LuaResult<f64> {
    let value = read_input(state, index)?;
    coerce_number(state, value)
        .filter(|seconds| seconds.is_finite())
        .map(keep_low_milliseconds)
        .ok_or_else(|| usage_error(state, index, SET_COOLDOWN_USAGE))
}

/// The client keeps only the low 32 bits of the milliseconds (answer 350). INFERRED: they are
/// unsigned, and a number outside 64 bits gives 0.
fn keep_low_milliseconds(seconds: f64) -> f64 {
    let milliseconds = (seconds * 1000.0).trunc();
    if (f64::from(i32::MIN)..=f64::from(u32::MAX)).contains(&milliseconds) {
        return seconds;
    }
    if milliseconds.abs() >= -(i64::MIN as f64) {
        return 0.0;
    }
    f64::from(milliseconds as i64 as u32) / 1000.0
}

/// Argument 4 of `SetCooldown` and `SetCooldownUNIX`; nil is 1.
fn read_mod_rate(state: &LuaState, usage: &str) -> LuaResult<f64> {
    if stack_val(state, 4).is_nil() {
        return Ok(1.0);
    }
    read_checked(state, 4, NumberKind::Float, usage)
}

fn read_checked(state: &LuaState, index: i32, kind: NumberKind, usage: &str) -> LuaResult<f64> {
    checked_number(state, read_input(state, index)?, kind, usage)
        .map_err(|reason| usage_error(state, index, &reason))
}

/// A time or a rate of the other setters. The client does not store NaN, infinity or
/// a value outside the 32-bit float range (answer 221). That it raises an error
/// is INFERRED; its text is UNKNOWN.
fn read_cooldown_number(state: &LuaState, index: i32) -> LuaResult<f64> {
    let value = val_to_f64(read_input(state, index)?);
    if !value.is_finite() {
        return Err(rilua::runtime_error("must be a finite number"));
    }
    if value.abs() > f64::from(f32::MAX) {
        return Err(rilua::runtime_error("outside of expected range"));
    }
    Ok(value)
}

fn read_input(state: &LuaState, index: i32) -> LuaResult<Val> {
    let input = stack_val(state, index);
    #[cfg(feature = "retail-12-0-5")]
    let input = rilua::table_security::unwrap_secret(state, input)?;
    Ok(input)
}

fn cooldown_inputs_are_secret(state: &LuaState, indices: std::ops::RangeInclusive<i32>) -> bool {
    cfg!(feature = "retail-12-0-5")
        && indices
            .into_iter()
            .any(|index| rilua::table_security::is_secret_value(state, stack_val(state, index)))
}

pub(super) fn set_cooldown(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    if !can_change_protected_state_for(state, id) {
        emit_addon_action_blocked(state, id, "SetCooldown");
        return Ok(0);
    }
    apply_cooldown(state, id)
}

fn apply_cooldown(state: &mut LuaState, id: u64) -> LuaResult<u32> {
    let start = read_cooldown_seconds(state, 2)?;
    let duration = read_cooldown_seconds(state, 3)?;
    let mod_rate = read_mod_rate(state, SET_COOLDOWN_USAGE)?;
    let secret = cooldown_inputs_are_secret(state, 2..=4);
    let timing = Timing {
        start,
        duration,
        mod_rate,
        secret,
        unix: false,
    };
    set_timing(state, id, timing)?;
    Ok(0)
}

/// A `SetCooldownUNIX` time: whole seconds in the unsigned 32-bit range.
fn read_unix_seconds(state: &LuaState, index: i32) -> LuaResult<f64> {
    read_checked(state, index, NumberKind::Uint32, SET_COOLDOWN_UNIX_USAGE).map(f64::trunc)
}

pub(super) fn set_cooldown_unix(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    if !can_change_protected_state_for(state, id) {
        emit_addon_action_blocked(state, id, "SetCooldownUNIX");
        return Ok(0);
    }
    let start = read_unix_seconds(state, 2)?;
    let duration = read_unix_seconds(state, 3)?;
    let mod_rate = read_mod_rate(state, SET_COOLDOWN_UNIX_USAGE)?;
    let timing = Timing {
        start,
        duration,
        mod_rate,
        secret: cooldown_inputs_are_secret(state, 2..=4),
        unix: true,
    };
    set_timing(state, id, timing)?;
    Ok(0)
}

pub(super) fn set_cooldown_from_expiration_time(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    if !can_change_protected_state_for(state, id) {
        emit_addon_action_blocked(state, id, "SetCooldownFromExpirationTime");
        return Ok(0);
    }
    let expiration = read_cooldown_number(state, 2)?;
    let duration = read_cooldown_number(state, 3)?;
    let mod_rate = read_cooldown_number(state, 4)?;
    let secret = cooldown_inputs_are_secret(state, 2..=4);
    let timing = Timing {
        start: expiration - duration,
        duration,
        mod_rate,
        secret,
        unix: false,
    };
    set_timing(state, id, clamp_start(timing))?;
    Ok(0)
}

pub(super) fn set_cooldown_duration(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    if !can_change_protected_state_for(state, id) {
        emit_addon_action_blocked(state, id, "SetCooldownDuration");
        return Ok(0);
    }
    let duration = read_cooldown_number(state, 2)?;
    let mod_rate = read_cooldown_number(state, 3)?;
    let secret = cooldown_inputs_are_secret(state, 2..=3);
    if duration == 0.0 {
        keep_secret_mark(state, id, secret)?;
        return Ok(0);
    }
    let timing = Timing {
        start: start_now(state)?,
        duration,
        mod_rate,
        secret,
        unix: false,
    };
    set_timing(state, id, timing)?;
    Ok(0)
}

/// The start and the full duration that the getters give: milliseconds, or
/// seconds in Unix mode. Both roundings are native: 10 s at rate 3 gives 9999.
fn public_times(frame: &crate::widget::Frame) -> (f64, f64) {
    let units = if frame.cooldown_unix { 1.0 } else { 1000.0 };
    let stored = match frame.cooldown_bling_end {
        Some(_) => BLING_SECONDS,
        None => frame.cooldown_duration,
    };
    (
        frame.cooldown_start * units,
        (stored * units * frame.cooldown_mod_rate).round(),
    )
}

pub(super) fn get_cooldown_times(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    require_timing_readable(state, id)?;
    let sim = borrow_state(state)?;
    let (s, d) = sim.widgets.get(id).map(public_times).unwrap_or((0.0, 0.0));
    drop(sim);
    (s, d).into_stack(state)
}

pub(super) fn get_cooldown_duration(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    require_timing_readable(state, id)?;
    let sim = borrow_state(state)?;
    let v = sim
        .widgets
        .get(id)
        .map(|f| public_times(f).1)
        .unwrap_or(0.0);
    drop(sim);
    v.into_stack(state)
}

pub(super) fn get_cooldown_display_duration(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    require_timing_readable(state, id)?;
    let sim = borrow_state(state)?;
    let v = sim
        .widgets
        .get(id)
        .map(|f| f.cooldown_display_duration_ms)
        .unwrap_or(0.0);
    drop(sim);
    v.into_stack(state)
}

pub(super) fn clear(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    if !can_change_protected_state_for(state, id) {
        emit_addon_action_blocked(state, id, "Clear");
        return Ok(0);
    }
    clear_widget(state, id)?;
    Ok(0)
}

pub(super) fn pause(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let mut sim = borrow_state_mut(state)?;
    if let Some(group_id) = animation_group_id_for_frame(&sim, id)
        && let Some(group) = sim.animation_groups.get_mut(&group_id)
    {
        group.paused = true;
        group.playing = false;
        return Ok(0);
    }
    if let Some(f) = sim.widgets.get_mut_visual(id) {
        f.cooldown_paused = true;
    }
    Ok(0)
}

pub(super) fn resume(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let mut sim = borrow_state_mut(state)?;
    if let Some(group_id) = animation_group_id_for_frame(&sim, id)
        && let Some(group) = sim.animation_groups.get_mut(&group_id)
    {
        group.paused = false;
        group.playing = true;
        return Ok(0);
    }
    if let Some(f) = sim.widgets.get_mut_visual(id) {
        f.cooldown_paused = false;
    }
    Ok(0)
}

pub(super) fn is_paused(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let sim = borrow_state(state)?;
    if let Some(group_id) = animation_group_id_for_frame(&sim, id) {
        let paused = sim
            .animation_groups
            .get(&group_id)
            .map(|group| group.paused)
            .unwrap_or(false);
        drop(sim);
        return paused.into_stack(state);
    }
    let v = sim
        .widgets
        .get(id)
        .map(|f| f.cooldown_paused)
        .unwrap_or(false);
    drop(sim);
    v.into_stack(state)
}

pub(super) fn set_draw_swipe(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let draw = val_to_bool(stack_val(state, 2));
    let mut sim = borrow_state_mut(state)?;
    if let Some(f) = sim.widgets.get_mut_visual(id) {
        f.cooldown_draw_swipe = draw;
    }
    Ok(0)
}

pub(super) fn get_draw_swipe(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let sim = borrow_state(state)?;
    let v = sim
        .widgets
        .get(id)
        .map(|f| f.cooldown_draw_swipe)
        .unwrap_or(true);
    drop(sim);
    v.into_stack(state)
}

pub(super) fn set_draw_edge(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let draw = val_to_bool(stack_val(state, 2));
    let mut sim = borrow_state_mut(state)?;
    if let Some(f) = sim.widgets.get_mut_visual(id) {
        f.cooldown_draw_edge = draw;
    }
    ensure_edge_region(&mut sim, id);
    Ok(0)
}

pub(super) fn get_draw_edge(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let sim = borrow_state(state)?;
    let v = sim
        .widgets
        .get(id)
        .map(|f| f.cooldown_draw_edge)
        .unwrap_or(false);
    drop(sim);
    v.into_stack(state)
}

pub(super) fn set_draw_bling(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let draw = val_to_bool(stack_val(state, 2));
    let mut sim = borrow_state_mut(state)?;
    if let Some(f) = sim.widgets.get_mut_visual(id) {
        f.cooldown_draw_bling = draw;
    }
    Ok(0)
}

pub(super) fn get_draw_bling(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let sim = borrow_state(state)?;
    let v = sim
        .widgets
        .get(id)
        .map(|f| f.cooldown_draw_bling)
        .unwrap_or(true);
    drop(sim);
    v.into_stack(state)
}

pub(super) fn set_reverse(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let rev = val_to_bool(stack_val(state, 2));
    let mut sim = borrow_state_mut(state)?;
    if let Some(f) = sim.widgets.get_mut_visual(id) {
        f.cooldown_reverse = rev;
    }
    Ok(0)
}

pub(super) fn get_reverse(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let sim = borrow_state(state)?;
    let v = sim
        .widgets
        .get(id)
        .map(|f| f.cooldown_reverse)
        .unwrap_or(false);
    drop(sim);
    v.into_stack(state)
}

pub(super) fn set_hide_countdown_numbers(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let hide = val_to_bool(stack_val(state, 2));
    let mut sim = borrow_state_mut(state)?;
    if let Some(f) = sim.widgets.get_mut_visual(id) {
        f.cooldown_hide_countdown = hide;
    }
    Ok(0)
}

pub(super) fn get_hide_countdown_numbers(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let sim = borrow_state(state)?;
    let v = sim
        .widgets
        .get(id)
        .map(|f| f.cooldown_hide_countdown)
        .unwrap_or(false);
    drop(sim);
    v.into_stack(state)
}

pub(super) fn set_edge_scale(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let scale = val_to_f64(stack_val(state, 2));
    let mut sim = borrow_state_mut(state)?;
    if let Some(f) = sim.widgets.get_mut_visual(id) {
        f.cooldown_edge_scale = scale;
    }
    Ok(0)
}

pub(super) fn get_edge_scale(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let sim = borrow_state(state)?;
    let v = sim
        .widgets
        .get(id)
        .map(|f| f.cooldown_edge_scale)
        .unwrap_or(1.0);
    drop(sim);
    v.into_stack(state)
}

pub(super) fn set_minimum_countdown_duration(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let ms = val_to_f64(stack_val(state, 2));
    let mut sim = borrow_state_mut(state)?;
    if let Some(f) = sim.widgets.get_mut_visual(id) {
        f.cooldown_min_countdown_duration_ms = ms;
    }
    Ok(0)
}

pub(super) fn get_minimum_countdown_duration(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let sim = borrow_state(state)?;
    let v = sim
        .widgets
        .get(id)
        .map(|f| f.cooldown_min_countdown_duration_ms)
        .unwrap_or(0.0);
    drop(sim);
    v.into_stack(state)
}

pub(super) fn set_use_aura_display_time(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let enabled = val_to_bool(stack_val(state, 2));
    let mut sim = borrow_state_mut(state)?;
    if let Some(f) = sim.widgets.get_mut_visual(id) {
        f.cooldown_use_aura_display_time = enabled;
    }
    Ok(0)
}

pub(super) fn get_use_aura_display_time(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let sim = borrow_state(state)?;
    let v = sim
        .widgets
        .get(id)
        .map(|f| f.cooldown_use_aura_display_time)
        .unwrap_or(false);
    drop(sim);
    v.into_stack(state)
}

pub(super) fn set_use_circular_edge(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let enabled = val_to_bool(stack_val(state, 2));
    let mut sim = borrow_state_mut(state)?;
    if let Some(f) = sim.widgets.get_mut_visual(id) {
        f.cooldown_use_circular_edge = enabled;
    }
    Ok(0)
}

pub(super) fn set_countdown_abbrev_threshold(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let threshold = val_to_f64(stack_val(state, 2));
    let mut sim = borrow_state_mut(state)?;
    if let Some(f) = sim.widgets.get_mut_visual(id) {
        f.cooldown_countdown_abbrev_threshold_seconds = threshold;
    }
    Ok(0)
}

pub(super) fn get_countdown_abbrev_threshold(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let sim = borrow_state(state)?;
    let threshold = sim
        .widgets
        .get(id)
        .map(|f| f.cooldown_countdown_abbrev_threshold_seconds)
        .unwrap_or(0.0);
    drop(sim);
    threshold.into_stack(state)
}

pub(super) fn set_countdown_milliseconds_threshold(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let threshold = val_to_f64(stack_val(state, 2));
    let mut sim = borrow_state_mut(state)?;
    if let Some(f) = sim.widgets.get_mut(id) {
        f.cooldown_countdown_milliseconds_threshold_seconds = threshold;
    }
    Ok(0)
}

pub(super) fn get_countdown_milliseconds_threshold(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let sim = borrow_state(state)?;
    let threshold = sim
        .widgets
        .get(id)
        .map(|f| f.cooldown_countdown_milliseconds_threshold_seconds)
        .unwrap_or(0.0);
    drop(sim);
    threshold.into_stack(state)
}

pub(super) fn set_swipe_texture(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let path = opt_string(state, 2);
    let mut sim = borrow_state_mut(state)?;
    if let Some(f) = sim.widgets.get_mut_visual(id) {
        f.cooldown_swipe_texture = path;
    }
    Ok(0)
}

pub(super) fn set_bling_texture(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let path = opt_string(state, 2);
    let mut sim = borrow_state_mut(state)?;
    if let Some(f) = sim.widgets.get_mut_visual(id) {
        f.cooldown_bling_texture = path;
    }
    Ok(0)
}

pub(super) fn set_countdown_font(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let Some(font_name) = opt_string(state, 2) else {
        return Ok(0);
    };
    let font_object = font_object_from_arg(state, 2);
    let child_id = ensure_countdown_font_string(state, id);
    if let Some(child_id) = child_id {
        let font_path = font_object
            .clone()
            .and_then(|font| font_field_string(state, font, "__fontPath", "__font"));
        let font_height =
            font_object.and_then(|font| font_field_number(state, font, "__fontHeight", "__height"));
        let mut sim = borrow_state_mut(state)?;
        if let Some(child) = sim.widgets.get_mut_visual(child_id) {
            child.font = Some(font_path.unwrap_or(font_name));
            child.clear_string_height();
            if let Some(height) = font_height {
                child.load_font_size(height as f32);
            }
        }
    }
    Ok(0)
}

pub(super) fn get_countdown_font_string(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let child_id = ensure_countdown_font_string(state, id);
    match child_id {
        Some(cid) => {
            let val = frame_ref(state, cid)?;
            val.into_stack(state)
        }
        None => {
            state.push(Val::Nil);
            Ok(1)
        }
    }
}

fn call_duration_method(state: &mut LuaState, object: Val, name: &str) -> LuaResult<Val> {
    let key = Val::Str(state.gc.intern_string(name.as_bytes()));
    let method = state.gettable(object, key)?;
    call_function_state(state, method, &[object])
}

fn read_duration_number(state: &mut LuaState, object: Val, name: &str) -> LuaResult<f64> {
    match call_duration_method(state, object, name)? {
        Val::Num(value) => Ok(value),
        _ => Err(rilua::runtime_error(format!("{name} must return a number"))),
    }
}

pub(super) fn set_from_duration_object(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    if !can_change_protected_state_for(state, id) {
        emit_addon_action_blocked(state, id, "SetCooldownFromDurationObject");
        return Ok(0);
    }
    let duration_object = stack_val(state, 2);
    if matches!(duration_object, Val::Nil) {
        clear_widget(state, id)?;
        return Ok(0);
    }
    let secret = duration_has_secret_values(state, duration_object);
    let timing = read_cooldown_timing(state, duration_object, secret)?;
    apply_duration_timing(state, id, timing, secret)?;
    Ok(0)
}

fn read_cooldown_timing(
    state: &mut LuaState,
    object: Val,
    secret: bool,
) -> LuaResult<Option<[f64; 3]>> {
    // INFERRED (R88h192, R88h207 pending): only native duration objects can
    // transfer secret timing to the Retail widget. Lua getters remain guarded.
    if secret && ACTIVE.uses_retail_model() {
        let timing = read_cooldown_widget_timing(state)?;
        return Ok((timing[1] != 0.0).then_some(timing));
    }
    require_readable(state, secret)?;
    match call_duration_method(state, object, "IsZero")? {
        Val::Bool(true) => Ok(None),
        // `GetStartTime` of an end-set object can be limited to 0, and start + duration is then
        // not its end. The widget needs the configured end (answer 222 A3).
        Val::Bool(false) if is_duration_object(state, object) => {
            read_cooldown_widget_timing(state).map(Some)
        }
        Val::Bool(false) => Ok(Some([
            read_duration_number(state, object, "GetStartTime")?,
            read_duration_number(state, object, "GetTotalDuration")?,
            read_duration_number(state, object, "GetModRate")?,
        ])),
        _ => Err(rilua::runtime_error("IsZero must return a boolean")),
    }
}

fn apply_duration_timing(
    state: &mut LuaState,
    id: u64,
    timing: Option<[f64; 3]>,
    secret: bool,
) -> LuaResult<()> {
    let Some([start, duration, mod_rate]) = timing else {
        return apply_zero_duration(state, id, secret);
    };
    let timing = Timing {
        start,
        duration,
        mod_rate,
        secret,
        unix: false,
    };
    set_timing(state, id, clamp_start(timing))
}

/// A zero duration clears, unless the `clearIfZero` argument is false.
fn apply_zero_duration(state: &mut LuaState, id: u64, secret: bool) -> LuaResult<()> {
    let preserve = matches!(stack_val(state, 3), Val::Bool(false));
    if !preserve {
        clear_widget(state, id)?;
    }
    let mut sim = borrow_state_mut(state)?;
    if let Some(frame) = sim.widgets.get_mut_visual(id) {
        if !preserve {
            frame.secret_timing = secret;
        } else if secret && ACTIVE.uses_retail_model() {
            // A public readout would distinguish a secret zero from a nonzero input.
            frame.secret_timing = true;
        }
    }
    Ok(())
}

pub(super) fn set_edge_texture(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let path = opt_string(state, 2);
    let tint = super::shared::rgba_from_stack(state, 3);
    let mut sim = borrow_state_mut(state)?;
    if let Some(f) = sim.widgets.get_mut_visual(id) {
        f.cooldown_edge_texture = path;
        if let Some(tint) = tint {
            f.cooldown_edge_color = tint;
        }
    }
    ensure_edge_region(&mut sim, id);
    Ok(0)
}

pub(super) fn set_swipe_color(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let r = val_to_f64(stack_val(state, 2)) as f32;
    let g = val_to_f64(stack_val(state, 3)) as f32;
    let b = val_to_f64(stack_val(state, 4)) as f32;
    let a = val_to_f64(stack_val(state, 5)) as f32;
    let mut sim = borrow_state_mut(state)?;
    if let Some(f) = sim.widgets.get_mut_visual(id) {
        store_swipe_color(f, crate::widget::Color::new(r, g, b, a));
    }
    Ok(0)
}

pub(crate) fn store_swipe_color(cooldown: &mut crate::widget::Frame, color: crate::widget::Color) {
    let crate::widget::Color { r, g, b, a } = color;
    cooldown.attributes.insert(
        "__swipe_color".to_string(),
        crate::widget::AttributeValue::String(format!("{r},{g},{b},{a}")),
    );
}

pub(super) fn set_edge_color(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let r = val_to_f64(stack_val(state, 2)) as f32;
    let g = val_to_f64(stack_val(state, 3)) as f32;
    let b = val_to_f64(stack_val(state, 4)) as f32;
    let a = val_to_f64(stack_val(state, 5)) as f32;
    let mut sim = borrow_state_mut(state)?;
    if let Some(f) = sim.widgets.get_mut_visual(id) {
        f.cooldown_edge_color = crate::widget::Color::new(r, g, b, a);
    }
    Ok(0)
}

const SET_TEX_COORD_RANGE_USAGE: &str = "Usage: self:SetTexCoordRange(low, high)";

/// The client reads only the fields `x` and `y` of a table, and an error of an `__index` goes to
/// the caller (answer 384). The text for another type is INFERRED.
fn vector2_from_stack(state: &mut LuaState, index: i32) -> LuaResult<Option<(f32, f32)>> {
    let vector = stack_val(state, index);
    if !matches!(vector, Val::Table(_)) {
        return Err(usage_error(state, index, SET_TEX_COORD_RANGE_USAGE));
    }
    let x = vector_field(state, vector, "x")?;
    let y = vector_field(state, vector, "y")?;
    Ok(x.zip(y))
}

fn vector_field(state: &mut LuaState, vector: Val, name: &str) -> LuaResult<Option<f32>> {
    let key = create_string(state, name);
    let value = state.gettable(vector, key)?;
    Ok(coerce_number(state, value).map(|number| number as f32))
}

pub(super) fn set_tex_coord_range(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let Some((low_x, low_y)) = vector2_from_stack(state, 2)? else {
        return Ok(0);
    };
    let Some((high_x, high_y)) = vector2_from_stack(state, 3)? else {
        return Ok(0);
    };
    let mut sim = borrow_state_mut(state)?;
    if let Some(f) = sim.widgets.get_mut_visual(id) {
        f.cooldown_tex_coord_range = Some((low_x, low_y, high_x, high_y));
    }
    Ok(0)
}

// ---------------------------------------------------------------------------
// register_cooldown
// ---------------------------------------------------------------------------

const COOLDOWN_METHODS: &[(&'static str, rilua::vm::closure::RustFn)] = &[
    // Duration / expiration configuration
    ("SetCooldown", set_cooldown),
    ("SetCooldownUNIX", set_cooldown_unix),
    (
        "SetCooldownFromExpirationTime",
        set_cooldown_from_expiration_time,
    ),
    ("SetCooldownDuration", set_cooldown_duration),
    ("SetCooldownFromDurationObject", set_from_duration_object),
    ("GetCooldownTimes", get_cooldown_times),
    ("GetCooldownDuration", get_cooldown_duration),
    ("GetCooldownDisplayDuration", get_cooldown_display_duration),
    // Playback controls
    ("Pause", pause),
    ("Resume", resume),
    ("IsPaused", is_paused),
    // Drawing flags
    ("SetDrawSwipe", set_draw_swipe),
    ("GetDrawSwipe", get_draw_swipe),
    ("SetDrawEdge", set_draw_edge),
    ("GetDrawEdge", get_draw_edge),
    ("SetDrawBling", set_draw_bling),
    ("GetDrawBling", get_draw_bling),
    ("SetReverse", set_reverse),
    ("GetReverse", get_reverse),
    // Countdown number formatting
    #[cfg(feature = "retail-12-0-5")]
    ("SetCountdownFormatter", set_countdown_formatter),
    #[cfg(feature = "retail-12-0-5")]
    ("GetCountdownFormatter", get_countdown_formatter),
    ("SetHideCountdownNumbers", set_hide_countdown_numbers),
    ("GetHideCountdownNumbers", get_hide_countdown_numbers),
    (
        "SetMinimumCountdownDuration",
        set_minimum_countdown_duration,
    ),
    (
        "GetMinimumCountdownDuration",
        get_minimum_countdown_duration,
    ),
    (
        "SetCountdownAbbrevThreshold",
        set_countdown_abbrev_threshold,
    ),
    (
        "GetCountdownAbbrevThreshold",
        get_countdown_abbrev_threshold,
    ),
    (
        "SetCountdownMillisecondsThreshold",
        set_countdown_milliseconds_threshold,
    ),
    (
        "GetCountdownMillisecondsThreshold",
        get_countdown_milliseconds_threshold,
    ),
    // Edge scaling
    ("SetEdgeScale", set_edge_scale),
    ("GetEdgeScale", get_edge_scale),
    // Aura-display-time mode + circular edge
    ("SetUseAuraDisplayTime", set_use_aura_display_time),
    ("GetUseAuraDisplayTime", get_use_aura_display_time),
    ("SetUseCircularEdge", set_use_circular_edge),
    // Textures / fonts / colors
    ("SetSwipeTexture", set_swipe_texture),
    ("SetEdgeTexture", set_edge_texture),
    ("SetBlingTexture", set_bling_texture),
    ("SetCountdownFont", set_countdown_font),
    ("GetCountdownFontString", get_countdown_font_string),
    ("SetSwipeColor", set_swipe_color),
    ("SetEdgeColor", set_edge_color),
    ("SetTexCoordRange", set_tex_coord_range),
];

pub(super) fn register_cooldown(state: &mut LuaState, metatable: GcRef<Table>) -> LuaResult<()> {
    for (name, func) in COOLDOWN_METHODS {
        table_set_rust_fn(state, metatable, name, *func)?;
    }
    Ok(())
}
