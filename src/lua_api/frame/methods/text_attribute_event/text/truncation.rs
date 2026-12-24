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
use crate::render::indented_wrap::Wrap;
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
        lines: permitted_lines(frame, bounding_height(&sim, frame)),
        word_wrap: frame.word_wrap,
    }))
}

/// The explicit or anchored height; none when only the text sets it.
fn bounding_height(sim: &SimState, frame: &Frame) -> Option<f32> {
    let rect = crate::layout::compute_frame_rect(
        &sim.widgets,
        frame.id,
        sim.screen_width,
        sim.screen_height,
    );
    let height = rect.height / frame.effective_scale.max(1e-6);
    let from_text = frame.height_is_text_auto && (height - frame.height).abs() <= 0.01;
    (!from_text).then_some(height)
}

/// The lines `GetStringHeight()` counts, 0 for all. It reads the explicit size
/// only, never a size from anchors.
pub(super) fn string_height_lines(state: &LuaState, id: u64) -> LuaResult<u32> {
    let sim = borrow_state(state)?;
    let Some(own) = sim.widgets.get(id) else {
        return Ok(0);
    };
    let frame = text_measurement_frame(&sim, own);
    if frame.widget_type != WidgetType::FontString {
        return Ok(frame.max_lines);
    }
    if !frame.word_wrap {
        return Ok(1);
    }
    if frame.width_is_text_auto {
        return Ok(0);
    }
    let height = (!frame.height_is_text_auto).then_some(frame.height);
    Ok(permitted_lines(frame, height))
}

/// The line limit: `maxLines`, else the lines that fit in `height`. 0 is none.
fn permitted_lines(frame: &Frame, height: Option<f32>) -> u32 {
    match frame.max_lines {
        0 => height
            .filter(|height| *height > 0.0)
            .map_or(0, |height| lines_that_fit(frame, height)),
        limit => limit,
    }
}

/// Line n fits when n line heights and n - 1 spacings are not higher than
/// `height`. One line always counts.
fn lines_that_fit(frame: &Frame, height: f32) -> u32 {
    let line_height = crate::render::font::line_height_for_font_size(
        frame.font_size,
        frame.font_string_smooth_scaling,
    );
    let Some(line_height) = line_height else {
        return 0;
    };
    let text_scale = (frame.text_scale as f32).max(f32::MIN_POSITIVE);
    let spacing = frame.text_line_spacing;
    let lines = (height / text_scale + spacing + 0.01) / (line_height + spacing);
    (lines as u32).max(1)
}

fn text_is_cut(state: &LuaState, id: u64, limits: &LayoutLimits, non_space_wrap: bool) -> bool {
    let wraps = limits.word_wrap || non_space_wrap;
    if limits.lines > 0 {
        let lines = wrapped_line_count(state, id, limits.width.filter(|_| wraps));
        // A newline at the end adds no line that could be cut.
        let empty_end = usize::from(frame_text_measurement(state, id).0.ends_with('\n'));
        if lines.saturating_sub(empty_end) > limits.lines as usize {
            return true;
        }
    }
    // Without non-space wrap a word, or an unwrapped line, can leave the width.
    !non_space_wrap
        && limits
            .width
            .is_some_and(|width| a_line_overflows(state, id, width, limits.word_wrap))
}

fn a_line_overflows(state: &LuaState, id: u64, width: f32, word_wrap: bool) -> bool {
    let text_scale = (frame_text_scale_value(state, id) as f32).max(f32::MIN_POSITIVE);
    let width = width / text_scale;
    widest_line(state, id, word_wrap.then_some(width)) > width + 0.01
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
    let mut fonts = font_system.borrow_mut();
    let font = font.as_deref();
    let Some(markup) = markup else {
        return fonts.widest_line_width(&text, font, font_size, wrap_width);
    };
    let block = fonts.lay_out_markup(&markup, font, font_size, Wrap::from(wrap_width), false);
    block.map_or(0.0, |block| {
        block
            .lines
            .iter()
            .map(|line| line.width)
            .fold(0.0, f32::max)
    })
}

fn approximate_widest_line(text: &str, font_size: f32, word_wrap: bool) -> f32 {
    if !word_wrap {
        return approximate_text_width(text, font_size);
    }
    text.split_whitespace()
        .map(|word| approximate_text_width(word, font_size))
        .fold(0.0, f32::max)
}
