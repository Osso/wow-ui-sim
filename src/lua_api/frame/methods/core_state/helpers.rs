//! Private helpers shared across core_state submodules.

use crate::lua_api::methods::borrow_state;
use crate::lua_bridge::stack_val;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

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

fn raw_frame_size(state: &crate::lua_api::state::SimState, id: u64) -> (f32, f32) {
    state
        .widgets
        .get(id)
        .map(|frame| (frame.width, frame.height))
        .unwrap_or((0.0, 0.0))
}

pub(super) fn frame_size(state: &mut LuaState, id: u64, raw: bool) -> LuaResult<(f32, f32)> {
    if raw {
        let sim = borrow_state(state)?;
        return Ok(raw_frame_size(&sim, id));
    }

    let stored_font_string_height = {
        let sim = borrow_state(state)?;
        sim.widgets
            .get(id)
            .filter(|frame| {
                frame.widget_type == crate::widget::WidgetType::FontString && frame.width > 0.0
            })
            .map(|_| sim.widgets.stored_size(id).1)
    };
    if let Some((rect, effective_scale, _)) =
        crate::lua_api::rect_geometry::resolve_queryable_rect(state, id)?
    {
        let height = stored_font_string_height.unwrap_or(rect.height / effective_scale);
        return Ok((rect.width / effective_scale, height));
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
