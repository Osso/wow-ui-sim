//! The size that `GetWidth(true)` and `GetHeight(true)` report for a
//! FontString (clean-room 220 a).

use super::{Wrap, measure_text_width, measure_wrapped_height, truncation, wrap_before_text_scale};
use crate::lua_api::methods::borrow_state;
use crate::widget::{Frame, MINIMUM_FONTSTRING_EXTENT};
use rilua::LuaResult;
use rilua::vm::state::LuaState;

/// What the raw size reads from the object.
struct RawInputs {
    explicit: (Option<f32>, Option<f32>),
    /// Right minus left of the anchors; none without both edges, or when equal.
    anchored_width: Option<f32>,
    word_wrap: bool,
}

/// Width: the explicit width, else the width of the anchors, else the string
/// width. Height: the explicit height, else the height of the text at that
/// width; anchors never set it. Both are at least 1 unit.
pub(crate) fn font_string_raw_size(state: &LuaState, id: u64) -> LuaResult<(f32, f32)> {
    let Some(inputs) = read_raw_inputs(state, id)? else {
        return Ok((0.0, 0.0));
    };
    // None when the string sets its own width.
    let given_width = inputs
        .explicit
        .0
        .or(inputs.anchored_width)
        .map(|width| width.max(MINIMUM_FONTSTRING_EXTENT));
    let width = given_width
        .unwrap_or_else(|| (measure_text_width(state, id) as f32).max(MINIMUM_FONTSTRING_EXTENT));
    let height = match inputs.explicit.1 {
        Some(height) => height,
        None => text_height_at(state, id, given_width.filter(|_| inputs.word_wrap))?,
    };
    Ok((width, height.max(MINIMUM_FONTSTRING_EXTENT)))
}

fn read_raw_inputs(state: &LuaState, id: u64) -> LuaResult<Option<RawInputs>> {
    let sim = borrow_state(state)?;
    let screen = (sim.screen_width, sim.screen_height);
    Ok(sim.widgets.get(id).map(|frame| RawInputs {
        explicit: explicit_size(frame),
        anchored_width: crate::layout::anchored_width(&sim.widgets, id, screen)
            .filter(|width| *width != 0.0),
        word_wrap: frame.word_wrap,
    }))
}

fn explicit_size(frame: &Frame) -> (Option<f32>, Option<f32>) {
    let width = (frame.width != 0.0 && !frame.width_is_text_auto).then_some(frame.width);
    let height = (frame.height != 0.0 && !frame.height_is_text_auto).then_some(frame.height);
    (width, height)
}

fn text_height_at(state: &LuaState, id: u64, width: Option<f32>) -> LuaResult<f32> {
    let wrap = Wrap {
        max_lines: truncation::string_height_lines(state, id)?,
        ..wrap_before_text_scale(state, id, width)
    };
    Ok(measure_wrapped_height(state, id, wrap) as f32)
}
