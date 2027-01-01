use crate::lua_api::methods::borrow_state;
use crate::lua_api::methods::borrow_state_mut;
use crate::lua_api::methods::frame_ref;
use crate::lua_api::script_helpers::{
    ScriptRun, ScriptSource, for_each_dispatch_script, get_scripts_for_dispatch,
    run_script_entry_reporting,
};
use crate::widget::WidgetType;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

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
pub fn apply_slider_value(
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

/// Zero to `maximum`, then the value, as the client sets the health bar of a unit tooltip.
pub fn set_statusbar_health(
    state: &mut LuaState,
    id: u64,
    health: f64,
    maximum: f64,
) -> LuaResult<()> {
    set_widget_range(state, id, 0.0, maximum)?;
    set_statusbar_value(state, id, health, false)
}

pub fn set_statusbar_value(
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

pub fn fire_value_changed(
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

pub fn bar_value_is_secret(state: &LuaState, id: u64) -> LuaResult<bool> {
    use crate::lua_api::frame::methods::misc::secret::BAR_VALUE_SECRET_ASPECT;
    Ok(borrow_state(state)?.widgets.get(id).is_some_and(|frame| {
        frame.secret_timing || frame.explicit_secret_aspects & BAR_VALUE_SECRET_ASPECT != 0
    }))
}

/// A changed range runs `OnMinMaxChanged`, and then the old value applies again. A StatusBar:
/// VERIFIED on Mists (clean room answer 343, part 3b), INFERRED on the other clients.
pub fn set_widget_range(state: &mut LuaState, id: u64, min: f64, max: f64) -> LuaResult<()> {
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
