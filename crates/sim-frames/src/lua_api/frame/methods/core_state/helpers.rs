//! Private helpers shared across core_state submodules.

use crate::lua_api::frame::methods::text_attribute_event::keep_unresolved_string_height;
use crate::lua_api::methods::borrow_state;
use crate::lua_bridge::stack_val;
use rilua::LuaResult;
use rilua::vm::state::LuaState;

pub(super) fn frame_id(state: &LuaState, index: i32) -> LuaResult<u64> {
    crate::lua_api::methods::frame_id_from_stack(state, index)
}

pub(super) fn arg_bool(state: &LuaState, index: i32) -> bool {
    use crate::lua_bridge::FromStack;
    bool::from_stack(state, index).unwrap_or(false)
}

pub(super) fn opt_f32(state: &LuaState, index: i32) -> f32 {
    crate::lua_api::frame::methods::methods_helpers::numeric_f32(state, stack_val(state, index))
        .unwrap_or(0.0)
}

/// The size that `GetWidth(true)` and `GetHeight(true)` report: the stored
/// size, and for a FontString the rules of clean-room 220 a.
fn raw_frame_size(state: &mut LuaState, id: u64) -> LuaResult<(f32, f32)> {
    let Some((size, is_font_string)) = borrow_state(state)?.widgets.get(id).map(|frame| {
        let is_font_string = frame.widget_type == crate::widget::WidgetType::FontString;
        ((frame.width, frame.height), is_font_string)
    }) else {
        return Ok((0.0, 0.0));
    };
    if is_font_string {
        return crate::lua_api::frame::methods::text_attribute_event::font_string_raw_size(
            state, id,
        );
    }
    Ok(size)
}

fn resolved_size(state: &mut LuaState, id: u64) -> LuaResult<Option<(f32, f32)>> {
    let rect = crate::lua_api::rect_geometry::resolve_queryable_rect(state, id)?;
    Ok(rect.map(|(rect, scale, _)| (rect.width / scale, rect.height / scale)))
}

/// A FontString with an explicit height reports it, unless two anchors fix the height. An
/// automatic height is the one of the rectangle: a later spacing or line limit does not
/// change it before the next resolve (answer 286 a and b).
fn stored_font_string_height(state: &mut LuaState, id: u64) -> LuaResult<Option<f32>> {
    let sim = borrow_state(state)?;
    let applies = sim.widgets.get(id).is_some_and(|frame| {
        frame.widget_type == crate::widget::WidgetType::FontString
            && frame.width > 0.0
            && !frame.height_is_text_auto
            && !frame.anchored_spans().1
    });
    Ok(applies.then(|| sim.widgets.stored_size(id).1))
}

/// What a getter reads. Without a rectangle, a read of the height measures a
/// FontString and stores its string height.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum SizeRead {
    Width,
    Height,
}

pub(super) fn frame_size(
    state: &mut LuaState,
    id: u64,
    raw: bool,
    read: SizeRead,
) -> LuaResult<(f32, f32)> {
    if raw {
        return raw_frame_size(state, id);
    }

    let stored_height = stored_font_string_height(state, id)?;
    if let Some((width, height)) = resolved_size(state, id)? {
        return Ok((width, stored_height.unwrap_or(height)));
    }
    if read == SizeRead::Height {
        keep_unresolved_string_height(state, id)?;
    }
    Ok(borrow_state(state)?.widgets.stored_size(id))
}

pub(super) struct ExplicitSizeState {
    pub width: f32,
    pub height: f32,
    pub width_is_text_auto: bool,
    pub height_is_text_auto: bool,
}

pub(super) fn current_explicit_size_state(
    state: &crate::lua_api::state::SimState,
    id: u64,
) -> Option<ExplicitSizeState> {
    state.widgets.get(id).map(|frame| ExplicitSizeState {
        width: frame.width,
        height: frame.height,
        width_is_text_auto: frame.width_is_text_auto,
        height_is_text_auto: frame.height_is_text_auto,
    })
}

pub(super) fn clear_auto_width_flag(state: &mut crate::lua_api::state::SimState, id: u64) {
    if let Some(frame) = state.widgets.get_mut(id) {
        frame.width_is_text_auto = false;
    }
}

pub(super) fn clear_auto_height_flag(state: &mut crate::lua_api::state::SimState, id: u64) {
    if let Some(frame) = state.widgets.get_mut(id) {
        frame.height_is_text_auto = false;
    }
}

pub(super) fn apply_explicit_size(
    state: &mut crate::lua_api::state::SimState,
    id: u64,
    width: f32,
    height: f32,
) {
    if let Some(frame) = state.widgets.get_mut_visual(id) {
        frame.set_size(width, height);
        frame.width_is_text_auto = false;
        frame.height_is_text_auto = false;
    }
    state.widgets.queue_geometry_change(id);
}

pub(super) fn apply_explicit_width(
    state: &mut crate::lua_api::state::SimState,
    id: u64,
    width: f32,
) {
    if let Some(frame) = state.widgets.get_mut_visual(id) {
        frame.width = width;
        frame.width_is_text_auto = false;
    }
    state.widgets.queue_geometry_change(id);
}

pub(super) fn apply_explicit_height(
    state: &mut crate::lua_api::state::SimState,
    id: u64,
    height: f32,
) {
    if let Some(frame) = state.widgets.get_mut_visual(id) {
        frame.height = height;
        frame.height_is_text_auto = false;
    }
    state.widgets.queue_geometry_change(id);
}
