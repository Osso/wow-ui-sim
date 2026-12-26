//! The lines a FontString permits, for `IsTruncated()` and `GetStringHeight()`
//! (clean-room answer 203). `IsTruncated()` lays out the current text again.

use super::metrics::approximate_text_width;
use super::style::read_wrap_attribute;
use super::{
    constrained_text_width, frame_inline_icon_markup, frame_text_measurement,
    frame_text_scale_value, text_measurement_frame, wrapped_line_count,
};
use crate::lua_api::env::WowLuaAppData;
use crate::lua_api::methods::{borrow_state, frame_id_from_stack};
use crate::lua_api::state::SimState;
use crate::render::single_line::{
    bounding_height, leaves_limits, permitted_lines, widest_line_width,
};
use crate::widget::{Frame, WidgetType};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

/// What the text is laid out in, in FontString units.
struct LayoutLimits {
    /// The explicit or anchored width; none when the text sets the width.
    width: Option<f32>,
    /// `maxLines` or the lines that fit in the height; 0 is no limit.
    lines: u32,
    word_wrap: bool,
}

pub(crate) fn is_truncated(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let non_space_wrap = read_wrap_attribute(state, id, "__non_space_wrap")?;
    let truncated = read_layout_limits(state, id)?
        .is_some_and(|limits| text_is_cut(state, id, &limits, non_space_wrap));
    state.push(Val::Bool(truncated));
    Ok(1)
}

/// None without a font, a text or room for it.
fn read_layout_limits(state: &LuaState, id: u64) -> LuaResult<Option<LayoutLimits>> {
    let (text, ..) = frame_text_measurement(state, id);
    let sim = borrow_state(state)?;
    let Some(own) = sim.widgets.get(id) else {
        return Ok(None);
    };
    let frame = text_measurement_frame(&sim, own);
    let width = constrained_text_width(&sim, frame);
    if frame.font.is_none() || text.is_empty() || width.is_some_and(|width| width <= 0.0) {
        return Ok(None);
    }
    Ok(Some(LayoutLimits {
        width,
        lines: permitted_lines(
            frame,
            bounding_height(frame, rect_height(&sim, frame)),
            sim.px_per_unit(),
        ),
        word_wrap: frame.word_wrap,
    }))
}

fn rect_height(sim: &SimState, frame: &Frame) -> f32 {
    let size = (sim.screen_width, sim.screen_height);
    crate::layout::compute_frame_rect(&sim.widgets, frame.id, size.0, size.1).height
}

/// The lines that `GetStringHeight()` and the automatic height count, 0 for
/// all. It reads the explicit size only, never a size from anchors: without an
/// explicit width no line limit applies (answer 277 d).
pub(super) fn string_height_lines(state: &LuaState, id: u64) -> u32 {
    let sim = borrow_state(state).expect("sim state should exist");
    let Some(own) = sim.widgets.get(id) else {
        return 0;
    };
    let frame = text_measurement_frame(&sim, own);
    if frame.widget_type != WidgetType::FontString {
        return frame.max_lines;
    }
    if !frame.word_wrap {
        return 1;
    }
    if frame.width_is_text_auto {
        return 0;
    }
    let height = (!frame.height_is_text_auto).then_some(frame.height);
    permitted_lines(frame, height, sim.px_per_unit())
}

fn text_is_cut(state: &LuaState, id: u64, limits: &LayoutLimits, non_space_wrap: bool) -> bool {
    let wraps = limits.word_wrap || non_space_wrap;
    let line_count = || {
        let lines = wrapped_line_count(state, id, limits.width.filter(|_| wraps));
        // A newline at the end adds no line that could be cut.
        let empty_end = usize::from(frame_text_measurement(state, id).0.ends_with('\n'));
        lines.saturating_sub(empty_end)
    };
    let text_scale = (frame_text_scale_value(state, id) as f32).max(f32::MIN_POSITIVE);
    let width = limits.width.map(|width| width / text_scale);
    // Without non-space wrap a word, or an unwrapped line, can leave the width.
    let widest = || widest_line(state, id, width.filter(|_| limits.word_wrap));
    leaves_limits((width, limits.lines, non_space_wrap), line_count, widest)
}

/// The widest line when the text breaks between words at `wrap_width`, or only
/// at its newlines without one.
fn widest_line(state: &LuaState, id: u64, wrap_width: Option<f32>) -> f32 {
    let (text, font, font_size) = frame_text_measurement(state, id);
    let font_system = state
        .app_data::<WowLuaAppData>()
        .and_then(|app| app.font_system.as_ref());
    let Some(font_system) = font_system else {
        return approximate_widest_line(&text, font_size, wrap_width.is_some());
    };
    let markup = frame_inline_icon_markup(state, id);
    let pair = (text.as_str(), markup.as_deref());
    let mut fonts = font_system.borrow_mut();
    widest_line_width(&mut fonts, pair, (font.as_deref(), font_size), wrap_width)
}

fn approximate_widest_line(text: &str, font_size: f32, word_wrap: bool) -> f32 {
    if !word_wrap {
        return approximate_text_width(text, font_size);
    }
    text.split_whitespace()
        .map(|word| approximate_text_width(word, font_size))
        .fold(0.0, f32::max)
}
