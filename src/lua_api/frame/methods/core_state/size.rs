//! Frame size methods: GetWidth, GetHeight, GetSize, SetSize, SetWidth, SetHeight.

use super::helpers::{
    SizeRead, apply_explicit_height, apply_explicit_size, apply_explicit_width,
    clear_auto_height_flag, clear_auto_width_flag, current_explicit_size_state, frame_id,
    frame_size, opt_f32,
};
use crate::loader::stack_taint::with_secure_stack;
use crate::lua_api::frame::methods::methods_helpers::{
    can_change_protected_state_for, emit_addon_action_blocked,
};
#[cfg(feature = "retail-12-1-5")]
use crate::lua_api::frame::methods::text_attribute_event::measure_text_width;
use crate::lua_api::frame::methods::text_attribute_event::{
    MeasurementInputChange, refresh_after_measurement_input_change,
    refresh_auto_text_height_after_width_change, refresh_auto_text_width_after_zero_width,
};
use crate::lua_api::methods::{borrow_state, borrow_state_mut, call_function_state, frame_ref};
use crate::lua_api::script_helpers::{
    ScriptBinding, get_script as get_rilua_script, get_script_taint, set_script_binding_with_taint,
};
use crate::lua_bridge::FromStack;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

/// Width and height as `GetWidth` and `GetHeight` give them.
#[cfg(feature = "client-wrath")]
pub(crate) fn laid_out_size(state: &mut LuaState, id: u64) -> LuaResult<(f32, f32)> {
    let (width, _) = frame_size(state, id, false, SizeRead::Width)?;
    let (_, height) = frame_size(state, id, false, SizeRead::Height)?;
    Ok((width, height))
}

pub fn get_width(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id(state, 1)?;
    super::super::secret_origin::require_geometry_readable(state, id)?;
    let ignore = bool::from_stack(state, 2).ok().unwrap_or(false);
    let (width, _) = frame_size(state, id, ignore, SizeRead::Width)?;
    #[cfg(feature = "retail-12-1-5")]
    let width = invalid_font_string_width(state, id, ignore, width)?;
    #[cfg(not(feature = "retail-12-1-5"))]
    let width = f64::from(width);
    state.push(Val::Num(width));
    Ok(1)
}

/// VERIFIED (70688; 70783 applicability INFERRED): `pr46-49-decomp-answers.md`
/// (untracked decomp handoff) §R88az z3. With an invalid rectangle, GetWidth uses the
/// FontString accessor: explicit width first, otherwise measured text with a one-unit floor.
/// INFERRED (simulator mapping): "horizontal coordinate unavailable" is approximated by
/// whole-rectangle invalidity; the native per-axis case (invalid rectangle with a usable
/// nonzero horizontal span) is not modelled separately.
#[cfg(feature = "retail-12-1-5")]
fn invalid_font_string_width(
    state: &LuaState,
    id: u64,
    ignore_layout: bool,
    reported_width: f32,
) -> LuaResult<f64> {
    if ignore_layout {
        return Ok(f64::from(reported_width));
    }
    let needs_text_measurement = {
        let sim = borrow_state(state)?;
        sim.widgets.get(id).is_some_and(|frame| {
            let is_font_string = frame.widget_type == crate::widget::WidgetType::FontString;
            let has_invalid_rect = !frame.rect_valid || frame.layout_rect.is_none();
            let has_no_explicit_width = frame.width == 0.0 || frame.width_is_text_auto;
            is_font_string && has_invalid_rect && has_no_explicit_width
        })
    };
    if needs_text_measurement {
        let minimum = f64::from(crate::widget::MINIMUM_FONTSTRING_EXTENT);
        return Ok(measure_text_width(state, id).max(minimum));
    }
    Ok(f64::from(reported_width))
}

pub fn get_height(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id(state, 1)?;
    super::super::secret_origin::require_geometry_readable(state, id)?;
    let ignore = bool::from_stack(state, 2).ok().unwrap_or(false);
    let (_, height) = frame_size(state, id, ignore, SizeRead::Height)?;
    state.push(Val::Num(height as f64));
    Ok(1)
}

pub fn get_size(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id(state, 1)?;
    super::super::secret_origin::require_geometry_readable(state, id)?;
    let ignore = bool::from_stack(state, 2).ok().unwrap_or(false);
    let (width, height) = frame_size(state, id, ignore, SizeRead::Height)?;
    state.push(Val::Num(width as f64));
    state.push(Val::Num(height as f64));
    Ok(2)
}

fn read_size_input(state: &LuaState, index: i32) -> LuaResult<(f32, bool)> {
    let (value, secret) = super::super::secret_origin::unwrap_input(
        state,
        crate::lua_bridge::stack_val(state, index),
    )?;
    let number = if secret {
        match value {
            Val::Num(number) => number as f32,
            Val::Nil => 0.0,
            _ => {
                return Err(rilua::runtime_error(
                    "secret size input must contain a number or nil",
                ));
            }
        }
    } else {
        opt_f32(state, index)
    };
    Ok((number, secret))
}

fn is_nan_rejected(width: f32, height: f32) -> bool {
    crate::client_profile::ACTIVE.uses_wowless_pass_geometry()
        && (width.is_nan() || height.is_nan())
}

pub fn set_size(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id(state, 1)?;
    let (width, secret_width) = read_size_input(state, 2)?;
    let (height, secret_height) = read_size_input(state, 3)?;
    if is_nan_rejected(width, height) {
        return Ok(0);
    }
    if !can_change_protected_state_for(state, id) {
        emit_addon_action_blocked(state, id, "SetSize");
        return Ok(0);
    }
    let mut sim = borrow_state_mut(state)?;
    let Some(current) = current_explicit_size_state(&sim, id) else {
        return Ok(0);
    };

    if let Some(frame) = sim.widgets.get_mut(id) {
        frame.secret_width = secret_width;
        frame.secret_height = secret_height;
        frame.clear_string_height();
    }
    let size_changed = current.width != width || current.height != height;
    if size_changed {
        apply_explicit_size(&mut sim, id, width, height);
    } else {
        clear_auto_dimensions(&mut sim, id, &current);
    }
    drop(sim);
    finish_set_size(state, id, width, size_changed)
}

fn finish_set_size(
    state: &mut LuaState,
    id: u64,
    width: f32,
    size_changed: bool,
) -> LuaResult<u32> {
    if width == 0.0 {
        refresh_auto_text_width_after_zero_width(state, id);
    }
    if size_changed {
        finish_explicit_resize(state, id)?;
    }
    Ok(0)
}

fn clear_auto_dimensions(
    sim: &mut crate::lua_api::state::SimState,
    id: u64,
    current: &super::helpers::ExplicitSizeState,
) {
    if current.width_is_text_auto {
        clear_auto_width_flag(sim, id);
    }
    if current.height_is_text_auto {
        clear_auto_height_flag(sim, id);
    }
}

fn finish_explicit_resize(state: &mut LuaState, id: u64) -> LuaResult<()> {
    refresh_auto_text_height_after_width_change(state, id);
    mark_nearest_layout_parent_dirty(state, id);
    super::super::widgets::refresh_scroll_frames_for_resized_frame(state, id)
}

/// 12.1.0 `ResizeToBoundsRect()`: "resize a frame to match the bounds of its children".
/// INFERRED: the bounds are the union of the resolved rects of shown descendant frames and
/// regions with nonzero area; only the size changes (anchors and position are kept), and a
/// frame without such descendants is left unchanged.
#[cfg(any(feature = "retail-12-1-0", feature = "client-wowforever"))]
pub fn resize_to_bounds_rect(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id(state, 1)?;
    if !can_change_protected_state_for(state, id) {
        emit_addon_action_blocked(state, id, "ResizeToBoundsRect");
        return Ok(0);
    }
    let mut sim = borrow_state_mut(state)?;
    sim.ensure_layout_rects();
    let Some((width, height)) = descendant_bounds_size(&sim.widgets, id) else {
        return Ok(0);
    };
    apply_explicit_size(&mut sim, id, width, height);
    drop(sim);
    finish_explicit_resize(state, id)?;
    Ok(0)
}

/// Frame-unit size of the union of `id`'s shown descendants' rects.
#[cfg(any(feature = "retail-12-1-0", feature = "client-wowforever"))]
fn descendant_bounds_size(widgets: &crate::widget::WidgetRegistry, id: u64) -> Option<(f32, f32)> {
    let frame = widgets.get(id)?;
    let eff_scale = frame.effective_scale.max(1e-6);
    let mut pending = frame.children.clone();
    let mut bounds: Option<(f32, f32, f32, f32)> = None;
    while let Some(child_id) = pending.pop() {
        let Some(child) = widgets.get(child_id) else {
            continue;
        };
        if !child.visible {
            continue;
        }
        pending.extend(child.children.iter().copied());
        let Some(rect) = child
            .layout_rect
            .filter(|r| r.width > 0.0 && r.height > 0.0)
        else {
            continue;
        };
        let (left, top, right, bottom) =
            (rect.x, rect.y, rect.x + rect.width, rect.y + rect.height);
        bounds = Some(match bounds {
            None => (left, top, right, bottom),
            Some((l, t, r, b)) => (l.min(left), t.min(top), r.max(right), b.max(bottom)),
        });
    }
    bounds
        .map(|(left, top, right, bottom)| ((right - left) / eff_scale, (bottom - top) / eff_scale))
}

pub fn set_fixed_size(state: &mut LuaState) -> LuaResult<u32> {
    set_size(state)
}

pub fn set_width(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id(state, 1)?;
    let (width, secret_width) = read_size_input(state, 2)?;
    if crate::client_profile::ACTIVE.uses_wowless_pass_geometry() && width.is_nan() {
        return Ok(0);
    }
    if !can_change_protected_state_for(state, id) {
        emit_addon_action_blocked(state, id, "SetWidth");
        return Ok(0);
    }
    store_width(state, id, width, secret_width)
}

/// Store a width and refresh what follows from it. A FontString takes the
/// width of its text for 0.
pub(crate) fn store_width(
    state: &mut LuaState,
    id: u64,
    width: f32,
    secret_width: bool,
) -> LuaResult<u32> {
    let mut sim = borrow_state_mut(state)?;
    let Some(current) = current_explicit_size_state(&sim, id) else {
        return Ok(0);
    };

    if let Some(frame) = sim.widgets.get_mut(id) {
        frame.secret_width = secret_width;
        frame.clear_string_height();
    }
    let changed = current.width != width;
    if changed {
        apply_explicit_width(&mut sim, id, width);
    } else if current.width_is_text_auto && width != 0.0 {
        clear_auto_width_flag(&mut sim, id);
    }
    drop(sim);
    finish_width_change(state, id, changed)
}

fn finish_width_change(state: &mut LuaState, id: u64, changed: bool) -> LuaResult<u32> {
    let refresh_without_rect = !changed
        && borrow_state(state)?
            .widgets
            .get(id)
            .is_some_and(crate::widget::Frame::uses_item45_fontstring_measurement);
    if refresh_without_rect {
        refresh_after_measurement_input_change(
            state,
            id,
            MeasurementInputChange::HeightPreservingRect,
        );
        return Ok(0);
    }
    refresh_auto_text_width_after_zero_width(state, id);
    if changed {
        mark_nearest_layout_parent_dirty(state, id);
        refresh_auto_text_height_after_width_change(state, id);
        super::super::widgets::refresh_scroll_frames_for_resized_frame(state, id)?;
    }
    Ok(0)
}

pub fn set_height(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id(state, 1)?;
    let (height, secret_height) = read_size_input(state, 2)?;
    if crate::client_profile::ACTIVE.uses_wowless_pass_geometry() && height.is_nan() {
        return Ok(0);
    }
    if !can_change_protected_state_for(state, id) {
        emit_addon_action_blocked(state, id, "SetHeight");
        return Ok(0);
    }
    let mut sim = borrow_state_mut(state)?;
    let Some(current) = current_explicit_size_state(&sim, id) else {
        return Ok(0);
    };

    if let Some(frame) = sim.widgets.get_mut(id) {
        frame.secret_height = secret_height;
        frame.clear_string_height();
    }
    if current.height == height {
        if current.height_is_text_auto {
            clear_auto_height_flag(&mut sim, id);
        }
        return Ok(0);
    }

    apply_explicit_height(&mut sim, id, height);
    drop(sim);
    finish_explicit_resize(state, id)?;
    Ok(0)
}

/// The stock layout frames do not see a size change that the client makes. This tells the
/// nearest one, as its own `SetWidth` hooks do.
pub(crate) fn mark_nearest_layout_parent_dirty(state: &mut LuaState, id: u64) {
    if is_loading_addon(state) {
        return;
    }

    for ancestor_id in self_and_ancestors(state, id).into_iter().skip(1) {
        let Ok(frame) = frame_ref(state, ancestor_id) else {
            continue;
        };
        // The client does not call MarkDirty here: this bridge must not make
        // the caller of Show or SetWidth the source of the layout's OnUpdate.
        let marked = with_secure_stack(state, |state| {
            mark_layout_frame_dirty(state, ancestor_id, frame)
        });
        if let Ok(true) = marked {
            break;
        }
    }
}

/// Call the stock `MarkDirty` of a layout frame and put the OnUpdate scripts back. MarkDirty can
/// replace these scripts and collect garbage: the Lua stack keeps them until they are back.
fn mark_layout_frame_dirty(state: &mut LuaState, frame_id: u64, frame: Val) -> LuaResult<bool> {
    if !call_frame_method(state, frame, "IsLayoutFrame")?.is_truthy() {
        return Ok(false);
    }
    let previous_on_updates = on_update_snapshot(state, frame_id);
    let saved_top = state.top;
    for &(_, script, _) in &previous_on_updates {
        state.push(script);
    }
    let result = call_frame_method(state, frame, "MarkDirty");
    restore_custom_on_updates(state, previous_on_updates);
    state.top = saved_top;
    result.map(|_| true)
}

/// Nil when the frame does not have the method.
fn call_frame_method(state: &mut LuaState, frame: Val, name: &str) -> LuaResult<Val> {
    let key = Val::Str(state.gc.intern_string(name.as_bytes()));
    match state.gettable(frame, key)? {
        method @ Val::Function(_) => call_function_state(state, method, &[frame]),
        _ => Ok(Val::Nil),
    }
}

fn self_and_ancestors(state: &LuaState, id: u64) -> Vec<u64> {
    let Ok(sim) = borrow_state(state) else {
        return Vec::new();
    };
    std::iter::successors(Some(id), |id| {
        sim.widgets.get(*id).and_then(|frame| frame.parent_id)
    })
    .collect()
}

type OnUpdateEntry = (u64, Val, Option<rilua::vm::callinfo::TaintName>);

fn on_update_snapshot(state: &mut LuaState, id: u64) -> Vec<OnUpdateEntry> {
    self_and_ancestors(state, id)
        .into_iter()
        .filter_map(|frame_id| {
            let handler = get_rilua_script(state, frame_id, "OnUpdate")?;
            let taint = get_script_taint(state, frame_id, "OnUpdate", ScriptBinding::Normal);
            Some((frame_id, handler, taint))
        })
        .collect()
}

fn restore_custom_on_updates(state: &mut LuaState, previous_on_updates: Vec<OnUpdateEntry>) {
    for (frame_id, previous_on_update, taint) in previous_on_updates {
        let current_on_update = get_rilua_script(state, frame_id, "OnUpdate");
        if current_on_update != Some(previous_on_update) {
            set_script_binding_with_taint(
                state,
                frame_id,
                "OnUpdate",
                ScriptBinding::Normal,
                previous_on_update,
                taint.as_deref(),
            );
        }
    }
}

fn is_loading_addon(state: &mut LuaState) -> bool {
    borrow_state(state)
        .map(|sim| sim.loading_addon_index.is_some())
        .unwrap_or(false)
}
