//! Slider, CheckButton, shared value (Slider+StatusBar), and ScrollFrame methods.

use super::shared::{opt_string, val_to_bool, val_to_f64};
use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::frame::methods::button_anchor_hierarchy::region_label;
use crate::lua_api::frame::methods::methods_helpers::{
    can_change_protected_state_for, emit_addon_action_blocked, object_error,
    refuse_protected_change,
};
use crate::lua_api::frame::methods::methods_hierarchy::would_create_parent_cycle;
use crate::lua_api::globals::real::stdlib_arguments::usage_error;
use crate::lua_api::methods::{
    borrow_state, borrow_state_mut, extract_frame_id, frame_id_from_stack, frame_ref,
    sync_child_to_rilua,
};
use crate::lua_api::script_helpers::{
    ScriptRun, ScriptSource, for_each_dispatch_script, get_scripts_for_dispatch,
    run_script_entry_reporting,
};
use crate::lua_api::taint::message_with_taint;
use crate::lua_bridge::{IntoStack, stack_val, table_set_rust_fn, table_set_rust_fn_static};
use crate::widget::WidgetType;
use rilua::vm::gc::arena::GcRef;
use rilua::vm::state::LuaState;
use rilua::vm::table::Table;
use rilua::{LuaResult, Val};

mod checkbutton;
mod colorselect;
mod scroll_controller;
mod thumb_texture;

pub(super) use colorselect::COLORSELECT_TEXTURE_METHODS;

pub(super) const THUMB_TEXTURE_METHODS: &[(&str, rilua::vm::closure::RustFn)] = &[
    ("SetThumbTexture", thumb_texture::set_thumb_texture),
    ("GetThumbTexture", thumb_texture::get_thumb_texture),
];
pub(super) use checkbutton::register_checkbutton;
pub(super) use checkbutton::toggle_checkbutton_for_click;
pub(super) use colorselect::register_colorselect;

// ---------------------------------------------------------------------------
// Slider
// ---------------------------------------------------------------------------

pub(super) fn set_value_step(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let step = val_to_f64(stack_val(state, 2));
    let changed = store_slider_step(&mut *borrow_state_mut(state)?, id, step);
    if let Some(value) = changed {
        fire_value_changed(state, id, value, Some(false), ScriptSource::Stored)?;
    }
    Ok(0)
}

/// Store the step and move the value of a Slider to it. Returns the value when it changed.
pub(crate) fn store_slider_step(
    sim: &mut crate::lua_api::SimState,
    id: u64,
    step: f64,
) -> Option<f64> {
    let frame = sim.widgets.get_mut_visual(id)?;
    frame.slider_step = step;
    let (widget_type, value) = (frame.widget_type, frame.slider_value);
    if widget_type != WidgetType::Slider {
        return None;
    }
    apply_slider_value(sim, id, value, true)
}

pub(super) fn get_value_step(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let sim = borrow_state(state)?;
    let v = sim.widgets.get(id).map(|f| f.slider_step).unwrap_or(1.0);
    drop(sim);
    v.into_stack(state)
}

pub(super) fn set_orientation(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let orientation = opt_string(state, 2)
        .map(|s| s.to_uppercase())
        .unwrap_or_else(|| "HORIZONTAL".to_string());
    let mut sim = borrow_state_mut(state)?;
    if let Some(f) = sim.widgets.get_mut_visual(id) {
        f.slider_orientation = orientation;
    }
    sim.widgets.mark_statusbar_fill(id);
    if sim
        .widgets
        .get(id)
        .is_some_and(|f| f.widget_type == WidgetType::Slider)
    {
        sim.widgets.mark_rect_dirty(id);
    }
    Ok(0)
}

pub(super) fn get_orientation(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let orientation = {
        let sim = borrow_state(state)?;
        sim.widgets
            .get(id)
            .map(|f| f.slider_orientation.clone())
            .unwrap_or_else(|| "HORIZONTAL".to_string())
    };
    let val = crate::lua_api::methods::create_string(state, &orientation);
    val.into_stack(state)
}

pub(super) fn set_obey_step_on_drag(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let obey = val_to_bool(stack_val(state, 2));
    let mut sim = borrow_state_mut(state)?;
    if let Some(f) = sim.widgets.get_mut_visual(id) {
        f.slider_obey_step_on_drag = obey;
    }
    Ok(0)
}

pub(super) fn get_obey_step_on_drag(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let sim = borrow_state(state)?;
    let v = sim
        .widgets
        .get(id)
        .map(|f| f.slider_obey_step_on_drag)
        .unwrap_or(false);
    drop(sim);
    v.into_stack(state)
}

pub(super) fn set_steps_per_page(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let steps = val_to_f64(stack_val(state, 2)) as i32;
    let mut sim = borrow_state_mut(state)?;
    if let Some(f) = sim.widgets.get_mut_visual(id) {
        f.slider_steps_per_page = steps;
    }
    Ok(0)
}

pub(super) fn get_steps_per_page(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let sim = borrow_state(state)?;
    let v = sim
        .widgets
        .get(id)
        .map(|f| f.slider_steps_per_page)
        .unwrap_or(1);
    drop(sim);
    (v as f64).into_stack(state)
}

pub(super) fn is_dragging_thumb(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let sim = borrow_state(state)?;
    let v = sim.active_slider_thumb_drag_frame == Some(id);
    drop(sim);
    v.into_stack(state)
}

// ---------------------------------------------------------------------------
// Shared value (Slider + StatusBar)
// ---------------------------------------------------------------------------

/// Choose the nearest minimum-relative step or maximum endpoint, tying upward.
fn quantize_slider_value(value: f64, min: f64, max: f64, step: f64) -> f64 {
    let clamped = value.clamp(min, max);
    if !supports_slider_lattice(value, min, max, step) {
        return clamped;
    }
    if clamped == min || clamped == max {
        return clamped;
    }
    // Reconstruct both lattice points from their integer step index. Subtracting
    // a floating remainder then adding step drifts even an exact zero off-grid.
    let lower_index = ((clamped - min) / step).floor();
    let lower = (min + lower_index * step).clamp(min, max);
    let upper = (min + (lower_index + 1.0) * step).clamp(min, max);
    if (clamped - lower).abs() < (upper - clamped).abs() {
        lower
    } else {
        upper
    }
}

/// Limit lattice arithmetic to finite inputs and representable range spans.
fn supports_slider_lattice(value: f64, min: f64, max: f64, step: f64) -> bool {
    let finite_inputs = [value, min, max, step].into_iter().all(f64::is_finite);
    if !finite_inputs || step <= 0.0 {
        return false;
    }
    let span_overflows = min < 0.0 && max > f64::MAX + min;
    !span_overflows
}

/// Apply a Slider assignment, returning its effective value only when changed.
fn apply_slider_value(
    sim: &mut crate::lua_api::SimState,
    id: u64,
    value: f64,
    obey_step: bool,
) -> Option<f64> {
    let f = sim.widgets.get(id)?;
    let step = if obey_step { f.slider_step } else { 0.0 };
    let clamped = quantize_slider_value(value, f.slider_min, f.slider_max, step);
    if clamped == f.slider_value {
        return None;
    }
    sim.widgets.get_mut_visual(id).unwrap().slider_value = clamped;
    sim.widgets.mark_rect_dirty(id);
    Some(clamped)
}

pub fn set_slider_value_from_drag(state: &mut LuaState, id: u64, value: f64) -> LuaResult<()> {
    let changed = {
        let mut sim = borrow_state_mut(state)?;
        let Some(slider) = sim.widgets.get(id) else {
            return Ok(());
        };
        let obey_step = slider.slider_obey_step_on_drag;
        apply_slider_value(&mut sim, id, value, obey_step)
    };
    if let Some(value) = changed {
        fire_value_changed(state, id, value, Some(true), ScriptSource::Stored)?;
    }
    Ok(())
}

/// Apply `value` to a StatusBar, clamping and updating interpolation state. Returns the new value;
/// the first value of a bar is always new. VERIFIED on Mists (clean room answer 343, part 3b),
/// INFERRED on the other clients.
fn apply_statusbar_value(sim: &mut crate::lua_api::SimState, id: u64, value: f64) -> Option<f64> {
    let clamped = new_statusbar_value(sim, id, value)?;
    if let Some(f) = sim.widgets.get_mut_visual(id) {
        f.statusbar_has_value = true;
        f.statusbar_value = clamped;
        f.statusbar_interpolated_value = clamped;
        f.statusbar_interpolation_target = None;
    }
    sim.widgets.mark_statusbar_fill(id);
    Some(clamped)
}

/// The value limited to the range, if the bar takes it. A bar without a range, or with a timer,
/// takes no value (clean room answer 448, parts 5, 6 and 9).
fn new_statusbar_value(sim: &crate::lua_api::SimState, id: u64, value: f64) -> Option<f64> {
    let bar = sim.widgets.get(id)?;
    if !bar.statusbar_has_range || bar.statusbar_timer_direction.is_some() {
        return None;
    }
    let limited = value.clamp(bar.statusbar_min, bar.statusbar_max);
    (!bar.statusbar_has_value || limited != bar.statusbar_value).then_some(limited)
}

fn apply_statusbar_interpolated_value(sim: &mut crate::lua_api::SimState, id: u64, value: f64) {
    let Some(clamped) = new_statusbar_value(sim, id, value) else {
        return;
    };
    if let Some(f) = sim.widgets.get_mut_visual(id) {
        f.statusbar_has_value = true;
        f.statusbar_value = clamped;
        f.statusbar_interpolation_target = Some(clamped);
    }
    sim.widgets.mark_statusbar_fill(id);
}

/// `Enum.StatusBarInterpolation.ExponentialEaseOut`.
const EXPONENTIAL_EASE_OUT: f64 = 1.0;

pub(super) fn shared_set_value(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let value = read_bar_number(state, id, 2)?;
    let wtype = borrow_state(state)?.widgets.get(id).map(|f| f.widget_type);
    match wtype {
        Some(WidgetType::Slider) => {
            let clamped = {
                let mut sim = borrow_state_mut(state)?;
                apply_slider_value(&mut sim, id, value, true)
            };
            if let Some(value) = clamped {
                let treat_as_mouse_event = val_to_bool(stack_val(state, 3));
                fire_value_changed(
                    state,
                    id,
                    value,
                    Some(treat_as_mouse_event),
                    ScriptSource::CallerOrStored,
                )?;
            }
        }
        Some(WidgetType::StatusBar) => {
            let eases_out = stack_val(state, 3) == Val::Num(EXPONENTIAL_EASE_OUT);
            set_statusbar_value(state, id, value, eases_out)?;
        }
        _ => {}
    }
    Ok(0)
}

/// Zero to `maximum`, then the value, as the client sets the health bar of a unit tooltip.
pub(super) fn set_statusbar_health(
    state: &mut LuaState,
    id: u64,
    health: f64,
    maximum: f64,
) -> LuaResult<()> {
    set_widget_range(state, id, 0.0, maximum)?;
    set_statusbar_value(state, id, health, false)
}

fn set_statusbar_value(
    state: &mut LuaState,
    id: u64,
    value: f64,
    interpolate: bool,
) -> LuaResult<()> {
    let changed = {
        let mut sim = borrow_state_mut(state)?;
        if interpolate {
            apply_statusbar_interpolated_value(&mut sim, id, value);
            None
        } else {
            apply_statusbar_value(&mut sim, id, value)
        }
    };
    if let Some(value) = changed {
        fire_value_changed(state, id, value, None, ScriptSource::Stored)?;
    }
    Ok(())
}

fn fire_value_changed(
    state: &mut LuaState,
    id: u64,
    value: f64,
    treat_as_mouse_event: Option<bool>,
    source: ScriptSource,
) -> LuaResult<()> {
    let handlers = get_scripts_for_dispatch(state, id, "OnValueChanged");
    if handlers.is_empty() {
        return Ok(());
    }
    let frame = frame_ref(state, id)?;
    let value = script_number(state, id, value)?;
    let args = [
        frame,
        value,
        Val::Bool(treat_as_mouse_event.unwrap_or(false)),
    ];
    let arg_count = if treat_as_mouse_event.is_some() { 3 } else { 2 };
    let args = &args[..arg_count];
    for_each_dispatch_script(state, &handlers, args, |state, handler| {
        let _ = run_script_entry_reporting(state, ScriptRun::from_source(source), handler, args);
        Ok(())
    })
}

/// The number for the handlers of a bar, which can be of an add-on.
fn script_number(state: &mut LuaState, id: u64, value: f64) -> LuaResult<Val> {
    if bar_value_is_secret(state, id)? {
        return Ok(rilua::table_security::wrap_host_secret_number(state, value));
    }
    Ok(Val::Num(value))
}

pub(super) fn shared_get_value(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    crate::lua_api::frame::methods::secret_origin::require_timing_readable(state, id)?;
    let sim = borrow_state(state)?;
    let v = sim
        .widgets
        .get(id)
        .map(|f| match f.widget_type {
            WidgetType::Slider => f.slider_value,
            WidgetType::StatusBar => f.statusbar_value,
            _ => 0.0,
        })
        .unwrap_or(0.0);
    drop(sim);
    push_bar_number(state, id, v)?;
    Ok(1)
}

pub(super) fn shared_set_min_max_values(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let min = read_bar_number(state, id, 2)?;
    let max = read_bar_number(state, id, 3)?;
    set_widget_range(state, id, min, max)?;
    Ok(0)
}

/// A StatusBar takes secret numbers from every caller and keeps the mark; a Slider takes them only
/// from secure code (`SimpleStatusBarAPIDocumentation.lua`, `SimpleSliderAPIDocumentation.lua`).
fn read_bar_number(state: &mut LuaState, id: u64, index: i32) -> LuaResult<f64> {
    use crate::lua_api::frame::methods::misc::secret::{
        BAR_VALUE_SECRET_ASPECT, mark_secret_aspect,
    };
    use crate::lua_api::frame::methods::secret_origin::{read_display_input, unwrap_input};
    let input = stack_val(state, index);
    if !matches!(input, Val::Userdata(_)) {
        return Ok(val_to_f64(input));
    }
    let is_bar = borrow_state(state)?
        .widgets
        .get(id)
        .is_some_and(|frame| frame.widget_type == WidgetType::StatusBar);
    if !is_bar {
        return Ok(val_to_f64(unwrap_input(state, input)?.0));
    }
    let (value, secret) = read_display_input(state, input)?;
    if secret {
        mark_secret_aspect(state, id, BAR_VALUE_SECRET_ASPECT)?;
    }
    Ok(val_to_f64(value))
}

fn bar_value_is_secret(state: &LuaState, id: u64) -> LuaResult<bool> {
    use crate::lua_api::frame::methods::misc::secret::BAR_VALUE_SECRET_ASPECT;
    Ok(borrow_state(state)?
        .widgets
        .get(id)
        .is_some_and(|frame| frame.explicit_secret_aspects & BAR_VALUE_SECRET_ASPECT != 0))
}

/// A value of a bar for the caller: secret if the bar got a secret and the caller is an add-on.
pub(super) fn push_bar_number(state: &mut LuaState, id: u64, value: f64) -> LuaResult<()> {
    let secret = bar_value_is_secret(state, id)?;
    let value = crate::lua_api::globals::real::unit_secret_predicates::number_for_caller(
        state, value, secret,
    );
    state.push(value);
    Ok(())
}

/// A changed range runs `OnMinMaxChanged`, and then the old value applies again. A StatusBar:
/// VERIFIED on Mists (clean room answer 343, part 3b), INFERRED on the other clients.
fn set_widget_range(state: &mut LuaState, id: u64, min: f64, max: f64) -> LuaResult<()> {
    let Some(change) = commit_widget_range(state, id, min, max)? else {
        return Ok(());
    };
    fire_range_changed(state, id, change.min, max)?;
    let Some(old_value) = change.old_value else {
        return Ok(());
    };
    if !change.is_slider {
        return set_statusbar_value(state, id, old_value, false);
    }
    let changed = {
        let mut sim = borrow_state_mut(state)?;
        apply_slider_value(&mut sim, id, old_value, true)
    };
    if let Some(value) = changed {
        fire_value_changed(state, id, value, Some(false), ScriptSource::Stored)?;
    }
    Ok(())
}

struct RangeChange {
    is_slider: bool,
    min: f64,
    /// None for a StatusBar that never got a value.
    old_value: Option<f64>,
}

/// The range of a Slider or StatusBar, and its value if it ever got one.
fn range_and_value(frame: &crate::widget::Frame) -> Option<((f64, f64), Option<f64>)> {
    match frame.widget_type {
        WidgetType::Slider => Some((
            (frame.slider_min, frame.slider_max),
            Some(frame.slider_value),
        )),
        WidgetType::StatusBar => Some((
            (frame.statusbar_min, frame.statusbar_max),
            frame.statusbar_has_value.then_some(frame.statusbar_value),
        )),
        _ => None,
    }
}

/// Returns None when the range stays the same.
fn commit_widget_range(
    state: &mut LuaState,
    id: u64,
    min: f64,
    max: f64,
) -> LuaResult<Option<RangeChange>> {
    let mut sim = borrow_state_mut(state)?;
    let Some(frame) = sim.widgets.get(id) else {
        return Ok(None);
    };
    let min = checked_range_minimum(frame.widget_type, min, max)?;
    let is_slider = frame.widget_type == WidgetType::Slider;
    if !is_slider {
        start_statusbar_range(&mut sim, id);
    }
    let Some(frame) = sim.widgets.get(id) else {
        return Ok(None);
    };
    let old = range_and_value(frame).filter(|(range, _)| *range != (min, max));
    let Some((_, old_value)) = old else {
        return Ok(None);
    };
    if let Some(frame) = sim.widgets.get_mut_visual(id) {
        apply_widget_range(frame, min, max);
    }
    if is_slider {
        sim.widgets.mark_rect_dirty(id);
    } else {
        sim.widgets.mark_statusbar_fill(id);
    }
    Ok(Some(RangeChange {
        is_slider,
        min,
        old_value,
    }))
}

/// A range replaces a timer. The bar then has no value until the next `SetValue`.
fn start_statusbar_range(sim: &mut crate::lua_api::SimState, id: u64) {
    let starts = sim.widgets.get(id).is_some_and(|bar| {
        bar.widget_type == WidgetType::StatusBar
            && (!bar.statusbar_has_range || bar.statusbar_timer_direction.is_some())
    });
    if !starts {
        return;
    }
    if let Some(bar) = sim.widgets.get_mut(id) {
        bar.statusbar_has_range = true;
        if bar.statusbar_timer_direction.take().is_some() {
            bar.statusbar_has_value = false;
            bar.statusbar_interpolation_target = None;
        }
    }
}

fn fire_range_changed(state: &mut LuaState, id: u64, min: f64, max: f64) -> LuaResult<()> {
    let handlers = get_scripts_for_dispatch(state, id, "OnMinMaxChanged");
    if handlers.is_empty() {
        return Ok(());
    }
    let frame = frame_ref(state, id)?;
    let min = script_number(state, id, min)?;
    let max = script_number(state, id, max)?;
    let args = [frame, min, max];
    for_each_dispatch_script(state, &handlers, &args, |state, handler| {
        let _ = run_script_entry_reporting(state, ScriptRun::STORED, handler, &args);
        Ok(())
    })
}

fn checked_range_minimum(widget_type: WidgetType, min: f64, max: f64) -> LuaResult<f64> {
    if !matches!(widget_type, WidgetType::Slider | WidgetType::StatusBar) {
        return Ok(min);
    }
    if min.is_nan() || max.is_nan() {
        return Err(rilua::runtime_error(
            "SetMinMaxValues bounds must not be NaN",
        ));
    }
    if widget_type == WidgetType::Slider && min > max {
        return Err(rilua::runtime_error(
            "SetMinMaxValues minimum exceeds maximum",
        ));
    }
    Ok(min.min(max))
}

fn apply_widget_range(frame: &mut crate::widget::Frame, min: f64, max: f64) {
    match frame.widget_type {
        WidgetType::Slider => {
            frame.slider_min = min;
            frame.slider_max = max;
        }
        WidgetType::StatusBar => {
            frame.statusbar_min = min;
            frame.statusbar_max = max;
            if !frame.statusbar_has_value {
                frame.statusbar_value = frame.statusbar_value.clamp(min, max);
            }
            frame.statusbar_interpolated_value = frame.statusbar_interpolated_value.clamp(min, max);
            frame.statusbar_interpolation_target = frame
                .statusbar_interpolation_target
                .map(|target| target.clamp(min, max))
                .filter(|&target| target != frame.statusbar_interpolated_value);
        }
        _ => {}
    }
}

pub(super) fn shared_get_min_max_values(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    crate::lua_api::frame::methods::secret_origin::require_timing_readable(state, id)?;
    let sim = borrow_state(state)?;
    let (min, max) = sim
        .widgets
        .get(id)
        .map(|f| match f.widget_type {
            WidgetType::Slider => (f.slider_min, f.slider_max),
            WidgetType::StatusBar => (f.statusbar_min, f.statusbar_max),
            _ => (0.0, 1.0),
        })
        .unwrap_or((0.0, 1.0));
    drop(sim);
    push_bar_number(state, id, min)?;
    push_bar_number(state, id, max)?;
    Ok(2)
}

// ---------------------------------------------------------------------------
// ScrollFrame
// ---------------------------------------------------------------------------

fn scroll_viewport_size(sim: &crate::lua_api::SimState, id: u64) -> (f32, f32) {
    let rect =
        crate::layout::compute_frame_rect(&sim.widgets, id, sim.screen_width, sim.screen_height);
    (rect.width, rect.height)
}

fn scroll_ranges(sim: &crate::lua_api::SimState, id: u64) -> (f64, f64) {
    let size = sim
        .widgets
        .get(id)
        .and_then(|frame| frame.scroll_child_rect_size);
    let (width, height) = scroll_viewport_size(sim, id);
    scroll_ranges_from_size(size, width, height)
}

fn scroll_ranges_from_size(
    scroll_child_rect_size: Option<(f32, f32)>,
    own_width: f32,
    own_height: f32,
) -> (f64, f64) {
    let Some((child_width, child_height)) = scroll_child_rect_size else {
        return (0.0, 0.0);
    };
    (
        (child_width as f64 - own_width as f64).max(0.0),
        (child_height as f64 - own_height as f64).max(0.0),
    )
}

fn scroll_frames_affected_by_resize(state: &mut LuaState, resized_id: u64) -> LuaResult<Vec<u64>> {
    let sim = borrow_state(state)?;
    let mut affected = Vec::new();
    if sim
        .widgets
        .get(resized_id)
        .is_some_and(|frame| frame.scroll_child_id.is_some())
    {
        affected.push(resized_id);
    }

    let mut current_id = sim
        .widgets
        .get(resized_id)
        .and_then(|frame| frame.parent_id);
    while let Some(id) = current_id {
        let Some(frame) = sim.widgets.get(id) else {
            break;
        };
        if frame.scroll_child_id == Some(resized_id) {
            affected.push(id);
        }
        current_id = frame.parent_id;
    }
    Ok(affected)
}

fn fire_scroll_frame_event(
    state: &mut LuaState,
    frame_id: u64,
    handler_name: &str,
    args: &[Val],
) -> LuaResult<()> {
    let handlers = get_scripts_for_dispatch(state, frame_id, handler_name);
    if handlers.is_empty() {
        return Ok(());
    }
    let mut call_args = Vec::with_capacity(args.len() + 1);
    call_args.push(frame_ref(state, frame_id)?);
    call_args.extend_from_slice(args);
    for_each_dispatch_script(state, &handlers, &call_args, |state, handler| {
        let _ = run_script_entry_reporting(state, ScriptRun::STORED, handler, &call_args);
        Ok(())
    })
}

pub(super) fn refresh_scroll_frames_for_resized_frame(
    state: &mut LuaState,
    resized_id: u64,
) -> LuaResult<()> {
    for scroll_frame_id in scroll_frames_affected_by_resize(state, resized_id)? {
        refresh_scroll_child_rect(state, scroll_frame_id)?;
    }
    Ok(())
}

fn scroll_child_subtree_bounds(
    registry: &crate::widget::WidgetRegistry,
    root_id: u64,
    screen_width: f32,
    screen_height: f32,
) -> Option<(f32, f32)> {
    let mut cache = crate::layout::LayoutCache::default();
    let mut stack = vec![root_id];
    let mut bounds: Option<(f32, f32, f32, f32)> = None;

    while let Some(id) = stack.pop() {
        let rect = crate::layout::compute_frame_rect_cached(
            registry,
            id,
            screen_width,
            screen_height,
            &mut cache,
        )
        .rect;
        bounds = Some(match bounds {
            Some((min_x, min_y, max_x, max_y)) => (
                min_x.min(rect.x),
                min_y.min(rect.y),
                max_x.max(rect.x + rect.width),
                max_y.max(rect.y + rect.height),
            ),
            None => (rect.x, rect.y, rect.x + rect.width, rect.y + rect.height),
        });
        if let Some(frame) = registry.get(id) {
            stack.extend(frame.children.iter().copied());
        }
    }

    bounds.map(|(min_x, min_y, max_x, max_y)| (max_x - min_x, max_y - min_y))
}

pub(super) fn get_horizontal_scroll(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let (offset, secret) = {
        let sim = borrow_state(state)?;
        let frame = sim.widgets.get(id);
        let offset = frame.map(|frame| frame.scroll_horizontal).unwrap_or(0.0);
        let secret = cfg!(feature = "retail-12-0-7")
            && frame.is_some_and(|frame| {
                frame.secret_scroll_horizontal || frame.secret_scroll_vertical
            });
        (offset, secret)
    };
    let value = if secret {
        rilua::table_security::wrap_host_secret_number(state, offset)
    } else {
        Val::Num(offset)
    };
    state.push(value);
    Ok(1)
}

pub(super) fn set_horizontal_scroll(state: &mut LuaState) -> LuaResult<u32> {
    let secret =
        crate::lua_api::frame::methods::secret_origin::authenticate_retail_arguments(state)?;
    let id = frame_id_from_stack(state, 1)?;
    let offset = val_to_f64(stack_val(state, 2));
    if !can_change_protected_state_for(state, id) {
        emit_addon_action_blocked(state, id, "SetHorizontalScroll");
        return Ok(0);
    }
    let mut sim = borrow_state_mut(state)?;
    if cfg!(feature = "retail-12-0-7") {
        if let Some(frame) = sim.widgets.get_mut(id) {
            // INFERRED: public overwrite clears only this axis's origin.
            frame.secret_scroll_horizontal = secret;
        }
    }
    if sim
        .widgets
        .get(id)
        .is_some_and(|frame| frame.scroll_horizontal == offset)
    {
        return Ok(0);
    }
    if let Some(frame) = sim.widgets.get_mut_visual(id) {
        frame.scroll_horizontal = offset;
    }
    crate::lua_api::frame::methods::widget_scroll::invalidate_scroll_presentation(&mut sim, id);
    drop(sim);
    fire_scroll_frame_event(state, id, "OnHorizontalScroll", &[Val::Num(offset)])?;
    Ok(0)
}

pub(super) fn get_horizontal_scroll_range(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let range = scroll_ranges(&*borrow_state(state)?, id).0;
    state.push(Val::Num(range));
    Ok(1)
}

pub(super) fn get_vertical_scroll(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let (offset, secret) = {
        let sim = borrow_state(state)?;
        let frame = sim.widgets.get(id);
        let offset = frame.map(|frame| frame.scroll_vertical).unwrap_or(0.0);
        let secret = cfg!(feature = "retail-12-0-7")
            && frame.is_some_and(|frame| {
                frame.secret_scroll_horizontal || frame.secret_scroll_vertical
            });
        (offset, secret)
    };
    let value = if secret {
        rilua::table_security::wrap_host_secret_number(state, offset)
    } else {
        Val::Num(offset)
    };
    state.push(value);
    Ok(1)
}

pub(super) fn set_vertical_scroll(state: &mut LuaState) -> LuaResult<u32> {
    let secret =
        crate::lua_api::frame::methods::secret_origin::authenticate_retail_arguments(state)?;
    let id = frame_id_from_stack(state, 1)?;
    let offset = val_to_f64(stack_val(state, 2));
    if !can_change_protected_state_for(state, id) {
        emit_addon_action_blocked(state, id, "SetVerticalScroll");
        return Ok(0);
    }
    let mut sim = borrow_state_mut(state)?;
    if cfg!(feature = "retail-12-0-7") {
        if let Some(frame) = sim.widgets.get_mut(id) {
            // INFERRED: public overwrite clears only this axis's origin.
            frame.secret_scroll_vertical = secret;
        }
    }
    if sim
        .widgets
        .get(id)
        .is_some_and(|frame| frame.scroll_vertical == offset)
    {
        return Ok(0);
    }
    if let Some(frame) = sim.widgets.get_mut_visual(id) {
        frame.scroll_vertical = offset;
    }
    crate::lua_api::frame::methods::widget_scroll::invalidate_scroll_presentation(&mut sim, id);
    drop(sim);
    fire_scroll_frame_event(state, id, "OnVerticalScroll", &[Val::Num(offset)])?;
    Ok(0)
}

pub(super) fn get_vertical_scroll_range(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let range = scroll_ranges(&*borrow_state(state)?, id).1;
    state.push(Val::Num(range));
    Ok(1)
}

pub(super) fn get_scroll_child(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let child_id = {
        let sim = borrow_state(state)?;
        sim.widgets.get(id).and_then(|frame| frame.scroll_child_id)
    };
    match child_id {
        Some(child_id) => {
            let child = frame_ref(state, child_id)?;
            state.push(child);
        }
        None => state.push(Val::Nil),
    }
    Ok(1)
}

pub(super) fn set_scroll_child(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let child = scroll_child_id(state, stack_val(state, 2))?;
    // The order of the checks is native (clean-room 407). The order on Wrath is UNKNOWN.
    if child.is_none() && ACTIVE != ClientProfile::Wrath {
        let usage = "Usage: self:SetScrollChild(scrollChild)";
        return Err(usage_error(state, 2, usage));
    }
    if refuse_protected_change(state, id, "SetScrollChild") {
        return Ok(0);
    }
    let Some(child_id) = child else {
        let mut sim = borrow_state_mut(state)?;
        crate::lua_api::frame::methods::widget_scroll::clear_scroll_child(&mut sim, id);
        return Ok(0);
    };
    if refuse_protected_change(state, child_id, "SetScrollChild")
        || is_attached_scroll_child(state, id, child_id)?
    {
        return Ok(0);
    }
    refuse_scroll_child_loop(state, id, child_id)?;
    {
        let mut sim = borrow_state_mut(state)?;
        crate::lua_api::frame::methods::widget_scroll::assign_scroll_child(
            &mut sim, id, child_id, true,
        );
    }
    let _ = sync_child_to_rilua(state, id, "ScrollChild", child_id);
    Ok(0)
}

/// Only a frame can be a scroll child, not a region. The Wrath rule for a region is UNKNOWN:
/// Wrath still takes it.
fn scroll_child_id(state: &LuaState, child: Val) -> LuaResult<Option<u64>> {
    let Some(id) = extract_frame_id(state, child) else {
        return Ok(None);
    };
    let accepted =
        ACTIVE == ClientProfile::Wrath || borrow_state(state)?.widgets.is_frame(id) == Some(true);
    Ok(accepted.then_some(id))
}

/// The ScrollFrame itself and its ancestors cannot become its scroll child.
fn refuse_scroll_child_loop(state: &LuaState, id: u64, child_id: u64) -> LuaResult<()> {
    let sim = borrow_state(state)?;
    if !would_create_parent_cycle(&sim.widgets, child_id, Some(id)) {
        return Ok(());
    }
    // The native Wrath text is UNKNOWN: an error of our own, as in `SetParent`.
    if ACTIVE == ClientProfile::Wrath {
        return Err(rilua::runtime_error(
            "SetScrollChild would create a parent cycle",
        ));
    }
    let (scroll, child) = (region_label(&sim, id), region_label(&sim, child_id));
    let message = format!("{scroll}:SetScrollChild(): Would create a loop adding child {child}");
    Err(object_error(message_with_taint(state, &message)))
}

/// `SetParent` moves a scroll child away without ending its designation, so
/// both must agree before a second assignment is a no-op.
fn is_attached_scroll_child(state: &LuaState, id: u64, child_id: u64) -> LuaResult<bool> {
    let sim = borrow_state(state)?;
    let widgets = &sim.widgets;
    Ok(
        widgets.get(id).and_then(|frame| frame.scroll_child_id) == Some(child_id)
            && widgets.get(child_id).and_then(|child| child.parent_id) == Some(id),
    )
}

pub(super) fn update_scroll_child_rect(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    borrow_state_mut(state)?
        .pending_scroll_range_updates
        .insert(id);
    Ok(0)
}

pub(crate) fn tick_scroll_range_updates(state: &mut LuaState) -> LuaResult<()> {
    let mut pending = {
        let mut sim = borrow_state_mut(state)?;
        sim.pending_scroll_range_updates.drain().collect::<Vec<_>>()
    };
    pending.sort_unstable();
    for id in pending {
        refresh_scroll_child_rect(state, id)?;
    }
    Ok(())
}

pub(crate) fn tick_editor_scroll_range(state: &mut LuaState, scroll: u64) -> LuaResult<()> {
    let pending = borrow_state_mut(state)?
        .pending_scroll_range_updates
        .remove(&scroll);
    if pending {
        refresh_scroll_child_rect(state, scroll)?;
    }
    Ok(())
}

fn refresh_scroll_child_rect(state: &mut LuaState, id: u64) -> LuaResult<()> {
    let (old_ranges, new_size, own_width, own_height) = {
        let sim = borrow_state(state)?;
        let Some(frame) = sim.widgets.get(id) else {
            return Ok(());
        };
        let new_size = frame.scroll_child_id.and_then(|child_id| {
            scroll_child_subtree_bounds(&sim.widgets, child_id, sim.screen_width, sim.screen_height)
        });
        let (width, height) = scroll_viewport_size(&sim, id);
        let old_ranges = scroll_ranges_from_size(frame.scroll_child_rect_size, width, height);
        (old_ranges, new_size, width, height)
    };
    let new_ranges = scroll_ranges_from_size(new_size, own_width, own_height);
    let mut sim = borrow_state_mut(state)?;
    if let Some(frame) = sim.widgets.get_mut_visual(id) {
        frame.scroll_child_rect_size = new_size;
    }
    drop(sim);
    if old_ranges != new_ranges {
        fire_scroll_frame_event(
            state,
            id,
            "OnScrollRangeChanged",
            &[Val::Num(new_ranges.0), Val::Num(new_ranges.1)],
        )?;
    }
    Ok(())
}

// ---------------------------------------------------------------------------
// register_slider / register_shared_value / register_scrollframe / register_checkbutton
// ---------------------------------------------------------------------------

pub(super) fn register_slider(state: &mut LuaState, metatable: GcRef<Table>) -> LuaResult<()> {
    table_set_rust_fn_static(state, metatable, "SetValueStep", set_value_step)?;
    table_set_rust_fn_static(state, metatable, "GetValueStep", get_value_step)?;
    table_set_rust_fn_static(state, metatable, "SetOrientation", set_orientation)?;
    table_set_rust_fn_static(state, metatable, "GetOrientation", get_orientation)?;
    table_set_rust_fn_static(state, metatable, "SetObeyStepOnDrag", set_obey_step_on_drag)?;
    table_set_rust_fn_static(state, metatable, "GetObeyStepOnDrag", get_obey_step_on_drag)?;
    table_set_rust_fn_static(state, metatable, "SetStepsPerPage", set_steps_per_page)?;
    table_set_rust_fn_static(state, metatable, "GetStepsPerPage", get_steps_per_page)?;
    table_set_rust_fn_static(state, metatable, "IsDraggingThumb", is_dragging_thumb)?;
    for &(name, function) in THUMB_TEXTURE_METHODS {
        table_set_rust_fn_static(state, metatable, name, function)?;
    }
    table_set_rust_fn_static(
        state,
        metatable,
        "SetScrollPercentage",
        scroll_controller::set_scroll_percentage,
    )?;
    table_set_rust_fn_static(
        state,
        metatable,
        "GetScrollPercentage",
        scroll_controller::get_scroll_percentage,
    )?;
    table_set_rust_fn_static(
        state,
        metatable,
        "SetVisibleExtentPercentage",
        scroll_controller::set_visible_extent_percentage,
    )?;
    table_set_rust_fn_static(
        state,
        metatable,
        "GetVisibleExtentPercentage",
        scroll_controller::get_visible_extent_percentage,
    )?;
    table_set_rust_fn_static(
        state,
        metatable,
        "SetPanExtentPercentage",
        scroll_controller::set_pan_extent_percentage,
    )?;
    table_set_rust_fn_static(
        state,
        metatable,
        "GetPanExtentPercentage",
        scroll_controller::get_pan_extent_percentage,
    )?;
    table_set_rust_fn_static(
        state,
        metatable,
        "ScrollStepInDirection",
        scroll_controller::scroll_step_in_direction,
    )?;
    Ok(())
}

pub(super) fn register_shared_value(
    state: &mut LuaState,
    metatable: GcRef<Table>,
) -> LuaResult<()> {
    table_set_rust_fn_static(state, metatable, "SetValue", shared_set_value)?;
    table_set_rust_fn_static(state, metatable, "GetValue", shared_get_value)?;
    table_set_rust_fn_static(
        state,
        metatable,
        "SetMinMaxValues",
        shared_set_min_max_values,
    )?;
    table_set_rust_fn_static(
        state,
        metatable,
        "GetMinMaxValues",
        shared_get_min_max_values,
    )?;
    Ok(())
}

const SCROLLFRAME_METHODS: &[(&str, rilua::vm::closure::RustFn)] = &[
    ("GetHorizontalScroll", get_horizontal_scroll),
    ("SetHorizontalScroll", set_horizontal_scroll),
    ("GetHorizontalScrollRange", get_horizontal_scroll_range),
    ("GetVerticalScroll", get_vertical_scroll),
    ("SetVerticalScroll", set_vertical_scroll),
    ("GetVerticalScrollRange", get_vertical_scroll_range),
    ("GetScrollChild", get_scroll_child),
    ("SetScrollChild", set_scroll_child),
    ("UpdateScrollChildRect", update_scroll_child_rect),
];

pub(super) fn register_scrollframe(state: &mut LuaState, metatable: GcRef<Table>) -> LuaResult<()> {
    for (name, func) in SCROLLFRAME_METHODS {
        table_set_rust_fn(state, metatable, name, *func)?;
    }
    Ok(())
}
