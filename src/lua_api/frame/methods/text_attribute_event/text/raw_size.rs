//! The size that `GetWidth(true)` and `GetHeight(true)` report for a
//! FontString (clean-room 220 a).

use super::{measure_text_height, measure_text_width};
use crate::lua_api::methods::borrow_state;
use crate::widget::{Frame, MINIMUM_FONTSTRING_EXTENT};
use rilua::LuaResult;
use rilua::vm::state::LuaState;

/// What the raw size reads from the object.
struct RawInputs {
    /// The explicit width, else right minus left of the anchors. None when the
    /// string sets its own width: without both edges, or when they are equal.
    given_width: Option<f32>,
    explicit_height: Option<f32>,
    word_wrap: bool,
}

/// Width: the explicit width, else the width of the anchors, else the string
/// width. Height: the explicit height, else the height of the text at that
/// width; anchors never set it. Both are at least 1 unit.
pub(crate) fn font_string_raw_size(state: &LuaState, id: u64) -> LuaResult<(f32, f32)> {
    let Some(inputs) = read_raw_inputs(state, id)? else {
        return Ok((0.0, 0.0));
    };
    let given_width = inputs
        .given_width
        .map(|width| width.max(MINIMUM_FONTSTRING_EXTENT));
    let width = given_width
        .unwrap_or_else(|| (measure_text_width(state, id) as f32).max(MINIMUM_FONTSTRING_EXTENT));
    let height = match inputs.explicit_height {
        Some(height) => height,
        None => measure_text_height(state, id, given_width.filter(|_| inputs.word_wrap)) as f32,
    };
    Ok((width, height.max(MINIMUM_FONTSTRING_EXTENT)))
}

fn read_raw_inputs(state: &LuaState, id: u64) -> LuaResult<Option<RawInputs>> {
    let sim = borrow_state(state)?;
    let screen = (sim.screen_width, sim.screen_height);
    Ok(sim.widgets.get(id).map(|frame| {
        let (explicit_width, explicit_height) = explicit_size(frame);
        let anchored_width = || {
            crate::layout::anchored_width(&sim.widgets, id, screen).filter(|width| *width != 0.0)
        };
        RawInputs {
            given_width: explicit_width.or_else(anchored_width),
            explicit_height,
            word_wrap: frame.word_wrap,
        }
    }))
}

fn explicit_size(frame: &Frame) -> (Option<f32>, Option<f32>) {
    let width = (frame.width != 0.0 && !frame.width_is_text_auto).then_some(frame.width);
    let height = (frame.height != 0.0 && !frame.height_is_text_auto).then_some(frame.height);
    (width, height)
}
