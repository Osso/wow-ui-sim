//! Private helpers shared across core_state submodules.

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

/// The size that `GetWidth(true)` and `GetHeight(true)` report: the stored size.
/// A FontString takes an explicit size, else the span of two anchors, and is at
/// least 1 unit (answer 219).
fn raw_frame_size(state: &mut LuaState, id: u64) -> LuaResult<(f32, f32)> {
    let Some(frame) = borrow_state(state)?.widgets.get(id).map(RawSize::of) else {
        return Ok((0.0, 0.0));
    };
    if !frame.is_font_string {
        return Ok(frame.size);
    }
    let (width_spans, height_spans) = frame.anchored_spans;
    let uses_span = (
        width_spans && frame.no_explicit_size.0,
        height_spans && frame.no_explicit_size.1,
    );
    let span = if uses_span.0 || uses_span.1 {
        resolved_size(state, id)?
    } else {
        None
    };
    let width = span
        .filter(|_| uses_span.0)
        .map_or(frame.size.0, |size| size.0);
    let height = span
        .filter(|_| uses_span.1)
        .map_or(frame.size.1, |size| size.1);
    let minimum = crate::widget::MINIMUM_FONTSTRING_EXTENT;
    Ok((width.max(minimum), height.max(minimum)))
}

struct RawSize {
    size: (f32, f32),
    is_font_string: bool,
    no_explicit_size: (bool, bool),
    anchored_spans: (bool, bool),
}

impl RawSize {
    fn of(frame: &crate::widget::Frame) -> Self {
        Self {
            size: (frame.width, frame.height),
            is_font_string: frame.widget_type == crate::widget::WidgetType::FontString,
            no_explicit_size: (
                frame.width == 0.0 || frame.width_is_text_auto,
                frame.height == 0.0 || frame.height_is_text_auto,
            ),
            anchored_spans: frame.anchored_spans(),
        }
    }
}

fn resolved_size(state: &mut LuaState, id: u64) -> LuaResult<Option<(f32, f32)>> {
    let rect = crate::lua_api::rect_geometry::resolve_queryable_rect(state, id)?;
    Ok(rect.map(|(rect, scale, _)| (rect.width / scale, rect.height / scale)))
}

/// A FontString with an explicit or measured width reports its stored height,
/// unless two anchors fix the height.
fn stored_font_string_height(state: &mut LuaState, id: u64) -> LuaResult<Option<f32>> {
    let sim = borrow_state(state)?;
    let applies = sim.widgets.get(id).is_some_and(|frame| {
        frame.widget_type == crate::widget::WidgetType::FontString
            && frame.width > 0.0
            && !frame.anchored_spans().1
    });
    Ok(applies.then(|| sim.widgets.stored_size(id).1))
}

pub(super) fn frame_size(state: &mut LuaState, id: u64, raw: bool) -> LuaResult<(f32, f32)> {
    if raw {
        return raw_frame_size(state, id);
    }

    let stored_height = stored_font_string_height(state, id)?;
    if let Some((width, height)) = resolved_size(state, id)? {
        return Ok((width, stored_height.unwrap_or(height)));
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
