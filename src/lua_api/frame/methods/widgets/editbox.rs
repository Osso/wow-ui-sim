//! EditBox and text-spacing widget methods.

mod history;
mod registration;
mod security;
mod selection;

pub(crate) use security::ensure_lua_text_allowed;

pub(super) use history::{add_history_line, clear_history, get_history_lines, set_history_lines};

use super::shared::{opt_string, val_to_bool, val_to_f64};
use crate::lua_api::frame::methods::forbidden_aspects::ensure_forbidden_aspect_absent;
use crate::lua_api::frame::methods::text_attribute_event::{
    MeasurementInputChange, get_simple_html_spacing, is_simple_html_frame,
    refresh_after_measurement_input_change, refresh_auto_text_height_after_width_change,
    set_simple_html_spacing,
};
use crate::lua_api::methods::{
    borrow_state, borrow_state_mut, create_string, frame_id_from_stack, frame_ref,
    get_or_create_frame_fields, table_get, table_set,
};
use crate::lua_api::script_helpers::{
    ScriptRun, for_each_dispatch_script, get_scripts_for_dispatch, run_script_entry_reporting,
};
use crate::lua_bridge::{IntoStack, stack_val};
use crate::widget::WidgetType;
use rilua::vm::gc::arena::GcRef;
use rilua::vm::state::LuaState;
use rilua::vm::table::Table;
use rilua::{LuaResult, Val};

pub(super) fn set_focus(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    ensure_forbidden_aspect_absent(state, id, "ScriptedInput")?;
    acquire_editbox_focus(state, id)?;
    Ok(0)
}

/// Engine auto-focus when an autoFocus EditBox becomes visible. It takes the focus only
/// when no widget has it. A new box that is shown at once does not become visible in this
/// sense (answer 628). 12.1.0: skipped while the Shown secret aspect applies. INFERRED: the
/// aspect counts on the box or any ancestor, matching the IsVisible readability rule.
pub(crate) fn auto_focus_shown_editbox(state: &mut LuaState, id: u64) -> LuaResult<()> {
    let wants_focus = {
        let sim = borrow_state(state)?;
        sim.focused_frame_id.is_none()
            && sim.widgets.get(id).is_some_and(|frame| {
                frame.widget_type == WidgetType::EditBox && frame.editbox_auto_focus
            })
            && !has_secret_shown_in_chain(&sim.widgets, id)
    };
    if wants_focus {
        acquire_editbox_focus(state, id)?;
    }
    Ok(())
}

fn has_secret_shown_in_chain(widgets: &crate::widget::WidgetRegistry, id: u64) -> bool {
    let mut current = Some(id);
    while let Some(frame) = current.and_then(|id| widgets.get(id)) {
        if frame.secret_shown {
            return true;
        }
        current = frame.parent_id;
    }
    false
}

fn acquire_editbox_focus(state: &mut LuaState, id: u64) -> LuaResult<()> {
    // A focus request for an invisible box does nothing: no focus, no event, no later
    // focus on Show (VERIFIED on Retail and Mists, INFERRED on the other clients). The same
    // for a disabled box (VERIFIED on Retail, Forever and Mists, answer 628).
    let can_take_focus = {
        let sim = borrow_state(state)?;
        sim.widgets.is_ancestor_visible(id)
            && sim.widgets.get(id).is_some_and(|frame| frame.is_enabled())
    };
    if !can_take_focus {
        return Ok(());
    }
    let old_focus = replace_editbox_focus(state, id)?;
    if old_focus != Some(id) {
        if let Some(old_id) = old_focus {
            fire_focus_script(state, old_id, "OnEditFocusLost")?;
        }
        if borrow_state(state)?.focused_frame_id == Some(id) {
            fire_focus_script(state, id, "OnEditFocusGained")?;
        }
    }
    Ok(())
}

fn replace_editbox_focus(state: &mut LuaState, id: u64) -> LuaResult<Option<u64>> {
    let mut sim = borrow_state_mut(state)?;
    let old = sim.focused_frame_id;
    sim.focused_frame_id = Some(id);
    if let Some(old_id) = old
        && old_id != id
    {
        if let Some(frame) = sim.widgets.get_mut_visual(old_id) {
            frame.editbox_focused = false;
        }
        sim.widgets.mark_visual_dirty(old_id);
    }
    if let Some(frame) = sim.widgets.get_mut_visual(id) {
        frame.editbox_focused = true;
        if old != Some(id) {
            frame.mark_editbox_cursor_changed();
        }
    }
    sim.widgets.mark_visual_dirty(id);
    Ok(old)
}

fn fire_focus_script(state: &mut LuaState, id: u64, handler_name: &str) -> LuaResult<()> {
    let handlers = get_scripts_for_dispatch(state, id, handler_name);
    if handlers.is_empty() {
        return Ok(());
    }
    let args = [frame_ref(state, id)?];
    for_each_dispatch_script(state, &handlers, &args, |state, handler| {
        let _ = run_script_entry_reporting(state, ScriptRun::STORED, handler, &args);
        Ok(())
    })
}

pub(super) fn clear_focus(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    ensure_forbidden_aspect_absent(state, id, "ScriptedInput")?;
    release_focus(state, id)?;
    Ok(0)
}

/// Release the keyboard focus when the focused widget is no longer visible. Call this after
/// a change of visibility or parentage and before the OnHide handlers: the client fires
/// OnEditFocusLost first, and HasFocus() is false in both (VERIFIED on Retail 12.1.5.70688
/// and Mists 5.5.4.70631, INFERRED on the other clients). Reads only the focused frame and
/// its ancestors.
pub(crate) fn release_invisible_focus(state: &mut LuaState) -> LuaResult<()> {
    let invisible = {
        let sim = borrow_state(state)?;
        sim.focused_frame_id
            .filter(|&id| !sim.widgets.is_ancestor_visible(id))
    };
    match invisible {
        Some(id) => release_focus(state, id),
        None => Ok(()),
    }
}

/// Drop the focus if `id` still has it, then fire OnEditFocusLost.
fn release_focus(state: &mut LuaState, id: u64) -> LuaResult<()> {
    if drop_editbox_focus(state, id)? {
        fire_focus_script(state, id, "OnEditFocusLost")?;
    }
    Ok(())
}

fn drop_editbox_focus(state: &mut LuaState, id: u64) -> LuaResult<bool> {
    let mut sim = borrow_state_mut(state)?;
    if sim.focused_frame_id != Some(id) {
        return Ok(false);
    }
    sim.focused_frame_id = None;
    if let Some(frame) = sim.widgets.get_mut_visual(id) {
        frame.editbox_focused = false;
    }
    sim.widgets.mark_visual_dirty(id);
    Ok(true)
}

pub(super) fn has_focus(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    ensure_forbidden_aspect_absent(state, id, "QueryFocus")?;
    let sim = borrow_state(state)?;
    let v = sim.focused_frame_id == Some(id);
    drop(sim);
    v.into_stack(state)
}

pub(super) fn has_text(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let sim = borrow_state(state)?;
    let v = sim
        .widgets
        .get(id)
        .and_then(|f| f.text.as_ref())
        .is_some_and(|t| !t.is_empty());
    drop(sim);
    v.into_stack(state)
}

pub(super) fn set_cursor_position(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    ensure_forbidden_aspect_absent(state, id, "ScriptedInput")?;
    let pos = val_to_f64(stack_val(state, 2)) as i32;
    let mut sim = borrow_state_mut(state)?;
    if let Some(f) = sim.widgets.get_mut_visual(id) {
        let text = f.text.as_deref().unwrap_or("");
        let cursor = char_offset(text, pos) as i32;
        if f.editbox_cursor_pos != cursor {
            f.editbox_cursor_pos = cursor;
            f.mark_editbox_cursor_changed();
        }
    }
    Ok(0)
}

pub(super) fn get_cursor_position(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let sim = borrow_state(state)?;
    let v = sim
        .widgets
        .get(id)
        .map(|f| {
            byte_offset(
                f.text.as_deref().unwrap_or(""),
                f.editbox_cursor_pos.max(0) as usize,
            )
        })
        .unwrap_or(0);
    drop(sim);
    (v as f64).into_stack(state)
}

// Public offsets are bytes; internal cursor and selection positions are characters.
// A non-boundary byte offset maps to the preceding scalar boundary (not a native claim).
fn char_offset(text: &str, byte_pos: i32) -> usize {
    let mut boundary = (byte_pos.max(0) as usize).min(text.len());
    while !text.is_char_boundary(boundary) {
        boundary -= 1;
    }
    text[..boundary].chars().count()
}

fn byte_offset(text: &str, char_pos: usize) -> usize {
    text.char_indices()
        .nth(char_pos)
        .map(|(index, _)| index)
        .unwrap_or(text.len())
}

pub(super) fn get_num_letters(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let sim = borrow_state(state)?;
    let v = sim
        .widgets
        .get(id)
        .and_then(|f| f.text.as_ref())
        .map(|t| t.chars().count())
        .unwrap_or(0);
    drop(sim);
    (v as f64).into_stack(state)
}

pub(super) fn set_max_letters(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let max = val_to_f64(stack_val(state, 2)) as i32;
    let mut sim = borrow_state_mut(state)?;
    if let Some(f) = sim.widgets.get_mut_visual(id) {
        f.editbox_max_letters = max;
    }
    Ok(0)
}

pub(super) fn get_max_letters(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let sim = borrow_state(state)?;
    let v = sim
        .widgets
        .get(id)
        .map(|f| f.editbox_max_letters)
        .unwrap_or(0);
    drop(sim);
    (v as f64).into_stack(state)
}

pub(super) fn set_max_bytes(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let max = val_to_f64(stack_val(state, 2)) as i32;
    let mut sim = borrow_state_mut(state)?;
    if let Some(f) = sim.widgets.get_mut_visual(id) {
        f.editbox_max_bytes = max;
    }
    Ok(0)
}
pub(super) fn get_max_bytes(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let sim = borrow_state(state)?;
    let v = sim
        .widgets
        .get(id)
        .map(|f| f.editbox_max_bytes)
        .unwrap_or(0);
    drop(sim);
    (v as f64).into_stack(state)
}

pub(super) fn set_multi_line(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let value = val_to_bool(stack_val(state, 2));
    let mut sim = borrow_state_mut(state)?;
    if let Some(f) = sim.widgets.get_mut_visual(id) {
        f.editbox_multi_line = value;
    }
    Ok(0)
}

pub(super) fn is_multi_line(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let sim = borrow_state(state)?;
    let v = sim
        .widgets
        .get(id)
        .map(|f| f.editbox_multi_line)
        .unwrap_or(false);
    drop(sim);
    v.into_stack(state)
}

pub(super) fn set_auto_focus(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let value = val_to_bool(stack_val(state, 2));
    let mut sim = borrow_state_mut(state)?;
    if let Some(f) = sim.widgets.get_mut_visual(id) {
        f.editbox_auto_focus = value;
    }
    Ok(0)
}

pub(super) fn is_auto_focus(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let sim = borrow_state(state)?;
    let v = sim
        .widgets
        .get(id)
        .map(|f| f.editbox_auto_focus)
        .unwrap_or(false);
    drop(sim);
    v.into_stack(state)
}

pub(super) fn set_numeric(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let value = val_to_bool(stack_val(state, 2));
    let mut sim = borrow_state_mut(state)?;
    if let Some(f) = sim.widgets.get_mut_visual(id) {
        f.editbox_numeric = value;
    }
    Ok(0)
}

pub(super) fn is_numeric(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let sim = borrow_state(state)?;
    let v = sim
        .widgets
        .get(id)
        .map(|f| f.editbox_numeric)
        .unwrap_or(false);
    drop(sim);
    v.into_stack(state)
}

pub(super) fn set_password(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let value = val_to_bool(stack_val(state, 2));
    let mut sim = borrow_state_mut(state)?;
    if let Some(f) = sim.widgets.get_mut_visual(id) {
        f.editbox_password = value;
    }
    Ok(0)
}

pub(super) fn is_password(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let sim = borrow_state(state)?;
    let v = sim
        .widgets
        .get(id)
        .map(|f| f.editbox_password)
        .unwrap_or(false);
    drop(sim);
    v.into_stack(state)
}

pub(super) fn set_secure_text(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let value = val_to_bool(stack_val(state, 2));
    let mut sim = borrow_state_mut(state)?;
    if let Some(f) = sim.widgets.get_mut_visual(id) {
        f.editbox_secure_text = value;
    }
    Ok(0)
}

pub(super) fn is_secure_text(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let sim = borrow_state(state)?;
    let v = sim
        .widgets
        .get(id)
        .map(|f| f.editbox_secure_text)
        .unwrap_or(false);
    drop(sim);
    v.into_stack(state)
}

pub(super) fn set_security_disable_set_text(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let mut sim = borrow_state_mut(state)?;
    if let Some(f) = sim.widgets.get_mut_visual(id) {
        f.editbox_security_disable_set_text = true;
    }
    Ok(0)
}

pub(super) fn set_alphabetic_only(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let value = val_to_bool(stack_val(state, 2));
    let mut sim = borrow_state_mut(state)?;
    if let Some(f) = sim.widgets.get_mut_visual(id) {
        f.editbox_alphabetic_only = value;
    }
    Ok(0)
}

pub(super) fn is_alphabetic_only(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let sim = borrow_state(state)?;
    let v = sim
        .widgets
        .get(id)
        .map(|f| f.editbox_alphabetic_only)
        .unwrap_or(false);
    drop(sim);
    v.into_stack(state)
}

pub(super) fn set_numeric_full_range(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let value = val_to_bool(stack_val(state, 2));
    let mut sim = borrow_state_mut(state)?;
    if let Some(f) = sim.widgets.get_mut_visual(id) {
        f.editbox_numeric_full_range = value;
    }
    Ok(0)
}

pub(super) fn is_numeric_full_range(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let sim = borrow_state(state)?;
    let v = sim
        .widgets
        .get(id)
        .map(|f| f.editbox_numeric_full_range)
        .unwrap_or(false);
    drop(sim);
    v.into_stack(state)
}

pub(super) fn set_count_invisible_letters(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let value = val_to_bool(stack_val(state, 2));
    let mut sim = borrow_state_mut(state)?;
    if let Some(f) = sim.widgets.get_mut_visual(id) {
        f.editbox_count_invisible_letters = value;
    }
    Ok(0)
}

pub(super) fn is_count_invisible_letters(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let sim = borrow_state(state)?;
    let v = sim
        .widgets
        .get(id)
        .map(|f| f.editbox_count_invisible_letters)
        .unwrap_or(false);
    drop(sim);
    v.into_stack(state)
}

pub(super) fn set_visible_text_byte_limit(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let limit = val_to_f64(stack_val(state, 2)) as i32;
    let mut sim = borrow_state_mut(state)?;
    if let Some(f) = sim.widgets.get_mut_visual(id) {
        let changed = f.editbox_visible_text_byte_limit != limit;
        f.editbox_visible_text_byte_limit = limit;
        if changed {
            cut_stored_text(f);
        }
    }
    Ok(0)
}

/// Apply the limits to the text of the box. The cursor stays inside the text.
fn cut_stored_text(frame: &mut crate::widget::Frame) {
    let mut text = frame.text.clone().unwrap_or_default();
    let length = text.len();
    frame.limit_editbox_text(&mut text);
    if text.len() == length {
        return;
    }
    frame.take_editbox_selection();
    let letters = text.chars().count() as i32;
    frame.editbox_cursor_pos = frame.editbox_cursor_pos.min(letters);
    frame.text_stripped = Some(crate::render::strip_wow_markup(&text));
    frame.text_segments.clear();
    frame.text = Some(text);
    frame.mark_editbox_text_changed(None);
}

pub(super) fn get_visible_text_byte_limit(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let sim = borrow_state(state)?;
    let limit = sim
        .widgets
        .get(id)
        .map(|f| f.editbox_visible_text_byte_limit)
        .unwrap_or(0);
    drop(sim);
    (limit as f64).into_stack(state)
}

pub(super) fn set_security_disable_paste(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let mut sim = borrow_state_mut(state)?;
    if let Some(f) = sim.widgets.get_mut_visual(id) {
        f.editbox_security_disable_paste = true;
    }
    Ok(0)
}

pub(super) fn is_in_ime_composition_mode(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let sim = borrow_state(state)?;
    let v = sim
        .widgets
        .get(id)
        .map(|f| f.editbox_in_ime_composition_mode)
        .unwrap_or(false);
    drop(sim);
    v.into_stack(state)
}

pub(super) fn set_highlight_color(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let r = val_to_f64(stack_val(state, 2)) as f32;
    let g = val_to_f64(stack_val(state, 3)) as f32;
    let b = val_to_f64(stack_val(state, 4)) as f32;
    let a = match stack_val(state, 5) {
        Val::Num(n) => n as f32,
        _ => 1.0,
    };
    let mut sim = borrow_state_mut(state)?;
    if let Some(f) = sim.widgets.get_mut_visual(id) {
        f.editbox_highlight_color = crate::widget::Color::new(r, g, b, a);
    }
    Ok(0)
}

pub(super) fn get_highlight_color(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let sim = borrow_state(state)?;
    let color = sim
        .widgets
        .get(id)
        .map(|f| f.editbox_highlight_color)
        .unwrap_or(crate::widget::EDITBOX_HIGHLIGHT_COLOR);
    drop(sim);
    (
        color.r as f64,
        color.g as f64,
        color.b as f64,
        color.a as f64,
    )
        .into_stack(state)
}

pub(super) fn get_utf8_cursor_position(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let sim = borrow_state(state)?;
    let cursor = sim
        .widgets
        .get(id)
        .map(|f| f.editbox_cursor_pos)
        .unwrap_or(0);
    drop(sim);
    (cursor as f64).into_stack(state)
}

fn desired_width_field(state: &mut LuaState, id: u64) -> Option<f32> {
    let fields = get_or_create_frame_fields(state, id);
    match table_get(state, fields, "desiredWidth") {
        rilua::Val::Num(width) => Some(width as f32),
        _ => None,
    }
}

fn set_width_from_desired(state: &mut LuaState, id: u64, width: f32) {
    if let Ok(mut sim) = borrow_state_mut(state) {
        if let Some(frame) = sim.widgets.get_mut_visual(id) {
            frame.width = width;
            frame.width_is_text_auto = false;
        }
        sim.widgets.mark_rect_dirty(id);
    }
    refresh_auto_text_height_after_width_change(state, id);
}

pub(super) fn set_desired_width(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let width = val_to_f64(stack_val(state, 2)) as f32;
    let fields = get_or_create_frame_fields(state, id);
    table_set(state, fields, "desiredWidth", rilua::Val::Num(width as f64));
    set_width_from_desired(state, id, width);
    Ok(0)
}

pub(super) fn get_desired_width(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let width = desired_width_field(state, id).or_else(|| {
        let sim = borrow_state(state).ok()?;
        sim.widgets.get(id).map(|f| f.width)
    });
    state.push(rilua::Val::Num(width.unwrap_or(0.0) as f64));
    Ok(1)
}

pub(super) fn get_scaled_desired_width(state: &mut LuaState) -> LuaResult<u32> {
    get_desired_width(state)
}

pub(super) fn get_desired_height(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let height = {
        let sim = borrow_state(state)?;
        sim.widgets.get(id).map(|f| f.height)
    };
    state.push(rilua::Val::Num(height.unwrap_or(0.0) as f64));
    Ok(1)
}

pub(super) fn get_scaled_desired_height(state: &mut LuaState) -> LuaResult<u32> {
    get_desired_height(state)
}

pub(super) fn update_width(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    if let Some(width) = desired_width_field(state, id) {
        set_width_from_desired(state, id, width);
    }
    Ok(0)
}

pub(super) fn on_text_scale_updated(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    if let Some(width) = desired_width_field(state, id) {
        set_width_from_desired(state, id, width);
    }
    Ok(0)
}

pub(super) fn set_number(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let text = val_to_f64(stack_val(state, 2)).to_string();
    ensure_lua_text_allowed(state, id, "SetNumber")?;
    crate::lua_api::frame::methods::text_attribute_event::set_frame_text_value(
        state,
        id,
        Some(text),
        false,
    )
}

pub(super) fn get_number(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let sim = borrow_state(state)?;
    let v = sim
        .widgets
        .get(id)
        .and_then(|f| f.text.as_ref())
        .and_then(|t| t.parse::<f64>().ok())
        .unwrap_or(0.0);
    drop(sim);
    v.into_stack(state)
}

pub(super) fn get_input_language(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let lang = {
        let sim = borrow_state(state)?;
        sim.widgets
            .get(id)
            .map(|f| f.editbox_input_language.clone())
            .unwrap_or_else(|| "ROMAN".to_string())
    };
    let val = create_string(state, &lang);
    val.into_stack(state)
}

pub(super) fn toggle_input_language(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let mut sim = borrow_state_mut(state)?;
    if let Some(f) = sim.widgets.get_mut_visual(id) {
        f.editbox_input_language = if f.editbox_input_language == "ROMAN" {
            "NATIVE".to_string()
        } else {
            "ROMAN".to_string()
        };
    }
    Ok(0)
}

pub(super) fn reset_input_mode(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let mut sim = borrow_state_mut(state)?;
    if let Some(f) = sim.widgets.get_mut_visual(id) {
        f.editbox_input_language = "ROMAN".to_string();
    }
    Ok(0)
}

pub(super) fn set_text_insets(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let l = val_to_f64(stack_val(state, 2)) as f32;
    let r = val_to_f64(stack_val(state, 3)) as f32;
    let t = val_to_f64(stack_val(state, 4)) as f32;
    let b = val_to_f64(stack_val(state, 5)) as f32;
    let mut sim = borrow_state_mut(state)?;
    if let Some(f) = sim.widgets.get_mut_visual(id) {
        f.editbox_text_insets = (l, r, t, b);
    }
    drop(sim);
    refresh_auto_text_height_after_width_change(state, id);
    Ok(0)
}

pub(super) fn get_text_insets(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let sim = borrow_state(state)?;
    let (l, r, t, b) = sim
        .widgets
        .get(id)
        .map(|f| f.editbox_text_insets)
        .unwrap_or((0.0, 0.0, 0.0, 0.0));
    drop(sim);
    (l as f64, r as f64, t as f64, b as f64).into_stack(state)
}

/// `SetSpacing(spacing)` — FontString/EditBox line spacing. A SimpleHTML frame
/// takes a text type first.
pub(super) fn set_spacing(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    if is_simple_html_frame(state, id) {
        return set_simple_html_spacing(state, id);
    }
    let spacing = val_to_f64(stack_val(state, 2)) as f32;
    let mut sim = borrow_state_mut(state)?;
    let Some(frame) = sim.widgets.get_mut(id) else {
        return Ok(0);
    };
    frame.own_font_property(crate::widget::FontProperties::SPACING);
    let spacing = frame.stored_line_spacing(spacing);
    if frame.text_line_spacing == spacing {
        return Ok(0);
    }
    frame.text_line_spacing = spacing;
    // A FontString keeps its rectangle; only its stored height follows.
    let change = match frame.widget_type {
        WidgetType::FontString => Some(MeasurementInputChange::HeightPreservingRect),
        _ => None,
    };
    sim.widgets.mark_visual_dirty(id);
    drop(sim);
    if let Some(change) = change {
        refresh_after_measurement_input_change(state, id, change);
    }
    Ok(0)
}

/// `GetSpacing()` — returns the spacing stored by `SetSpacing`.
pub(super) fn get_spacing(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    if is_simple_html_frame(state, id) {
        return get_simple_html_spacing(state, id);
    }
    let spacing = {
        let sim = borrow_state(state)?;
        sim.widgets
            .get(id)
            .map(|f| f.text_line_spacing)
            .unwrap_or(0.0)
    };
    (spacing as f64).into_stack(state)
}

/// The typed text without its markup, also for a password box; no value when nothing stays
/// (answer 620). INFERRED: the markup is what the native filter removes.
pub(super) fn get_display_text(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let text = {
        let sim = borrow_state(state)?;
        sim.widgets
            .get(id)
            .and_then(|frame| frame.text.as_deref())
            .map(crate::render::strip_display_markup)
            .unwrap_or_default()
    };
    if text.is_empty() {
        return Ok(0);
    }
    create_string(state, &text).into_stack(state)
}

pub(super) fn insert(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let text = opt_string(state, 2).unwrap_or_default();
    ensure_lua_text_allowed(state, id, "Insert")?;
    let inserted = {
        let mut sim = borrow_state_mut(state)?;
        sim.widgets
            .get_mut_visual(id)
            .map_or("", |frame| insert_editbox_text(frame, &text))
    };
    for character in inserted.chars() {
        let value = create_string(state, &character.to_string());
        super::super::text_attribute_event::fire_editbox_text_script(
            state,
            id,
            "OnChar",
            &[value],
            crate::lua_api::script_helpers::ScriptSource::Stored,
        )?;
    }
    Ok(0)
}

/// Returns the part of `text` that the limits of the box let in.
fn insert_editbox_text<'text>(frame: &mut crate::widget::Frame, text: &'text str) -> &'text str {
    let range = frame.take_editbox_selection().unwrap_or_else(|| {
        let pos = frame.editbox_cursor_pos.max(0) as usize;
        pos..pos
    });
    let current = frame.text.as_deref().unwrap_or("");
    let start = byte_offset(current, range.start);
    let end = byte_offset(current, range.end);
    let text = frame.fitting_editbox_insertion(&(start..end), text);
    let current = frame.text.get_or_insert_with(String::new);
    let cursor = current[..start].chars().count() + text.chars().count();
    current.replace_range(start..end, text);
    frame.text_stripped = Some(crate::render::strip_wow_markup(current));
    frame.text_segments.clear();
    frame.editbox_cursor_pos = cursor as i32;
    let inserted = !text.is_empty();
    if inserted || start != end {
        frame.mark_editbox_text_changed(inserted.then_some(true));
    }
    text
}

pub(super) fn set_blink_speed(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let speed = val_to_f64(stack_val(state, 2));
    let mut sim = borrow_state_mut(state)?;
    if let Some(f) = sim.widgets.get_mut_visual(id) {
        f.editbox_blink_speed = speed;
    }
    Ok(0)
}

pub(super) fn get_blink_speed(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let sim = borrow_state(state)?;
    let v = sim
        .widgets
        .get(id)
        .map(|f| f.editbox_blink_speed)
        .unwrap_or(0.5);
    drop(sim);
    v.into_stack(state)
}

pub(super) fn set_alt_arrow_key_mode(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let value = val_to_bool(stack_val(state, 2));
    let mut sim = borrow_state_mut(state)?;
    if let Some(f) = sim.widgets.get_mut_visual(id) {
        f.editbox_alt_arrow_key_mode = value;
    }
    Ok(0)
}

pub(super) fn get_alt_arrow_key_mode(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let sim = borrow_state(state)?;
    let v = sim
        .widgets
        .get(id)
        .map(|f| f.editbox_alt_arrow_key_mode)
        .unwrap_or(false);
    drop(sim);
    v.into_stack(state)
}

pub(super) fn register_editbox(state: &mut LuaState, metatable: GcRef<Table>) -> LuaResult<()> {
    registration::register_editbox(state, metatable)
}
