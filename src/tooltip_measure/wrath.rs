//! Wrath's ordered left-string width refinement, using simulator font metrics.

use super::{
    row_shadow_offset, shadowed_tooltip_face, tooltip_column_gap, tooltip_line_font_size,
    tooltip_line_rule, tooltip_text_insets,
};
use crate::lua_api::SimState;
use crate::lua_api::tooltip::TooltipData;
use crate::render::font::{LineRule, TextFace, WowFontSystem};

// Local UI values confirmed by clean-room report wow-tooltip-units-12340-facts.md
// (reconstruction0e4e9fe0). Left-wrap candidate, not a universal final-width cap.
const WRAP_CANDIDATE_CAP: f32 = 230.39999;
const MAX_WRAP_STARTS: usize = 30;
const ROW_GAP: f32 = 2.0;

pub(super) fn measure_tooltip(
    state: &mut SimState,
    id: u64,
    fonts: &mut WowFontSystem,
) -> (f32, f32) {
    let Some(td) = state.tooltips.get(&id).cloned() else {
        return (0.0, 0.0);
    };
    let rule = tooltip_line_rule(state, id);
    let mut width = unwrapped_width(state, &td, fonts, rule);
    let mut height = 0.0;
    for (index, line) in td.lines.iter().enumerate() {
        let face = row_face(state, (&td, index), false, rule);
        let left_width = refine_left_width(state, (&td, index), width, fonts, &face);
        let extra = attachment_width(state, &td, index);
        width = width.max(left_width + extra);
        let wrap_width = line.wrap.then_some(left_width);
        let left = td
            .row(&state.widgets, index, false)
            .text
            .unwrap_or_default();
        height += fonts.measure_markup_height(left, &face, wrap_width, 0.0);
        if index > 0 {
            height += td.line_spacing.unwrap_or(ROW_GAP);
        }
    }
    let insets = tooltip_text_insets();
    (
        width + insets.left + insets.right + td.padding[0],
        height + insets.top + insets.bottom,
    )
}

fn unwrapped_width(
    state: &SimState,
    td: &TooltipData,
    fonts: &mut WowFontSystem,
    rule: LineRule,
) -> f32 {
    td.lines
        .iter()
        .enumerate()
        .filter(|(_, line)| !line.wrap)
        .fold(td.min_width, |width, (index, _)| {
            let left = td
                .row(&state.widgets, index, false)
                .text
                .unwrap_or_default();
            let right = td.row(&state.widgets, index, true).text;
            let face = |right| row_face(state, (td, index), right, rule);
            let left_width = fonts.measure_markup_width(left, &face(false));
            let right_width =
                right.map_or(0.0, |text| fonts.measure_markup_width(text, &face(true)));
            let gap = tooltip_column_gap(left, right, 1.0);
            width.max(left_width + right_width + gap + attachment_width(state, td, index))
        })
}

/// The face of the left or right text of a row.
fn row_face(
    state: &SimState,
    (td, index): (&TooltipData, usize),
    right: bool,
    rule: LineRule,
) -> TextFace<'static> {
    let shadow = row_shadow_offset(td, &state.widgets, index, right);
    let size = tooltip_line_font_size(index);
    shadowed_tooltip_face(size, rule, state.window_shape(), shadow)
}

fn refine_left_width(
    state: &mut SimState,
    (td, index): (&TooltipData, usize),
    shared: f32,
    fonts: &mut WowFontSystem,
    face: &TextFace<'_>,
) -> f32 {
    let left_id = td.left_line_ids.get(index).copied();
    let left = td
        .row(&state.widgets, index, false)
        .text
        .unwrap_or_default();
    let measured = fonts.measure_markup_width(left, face);
    if !td.lines[index].wrap {
        return measured;
    }
    let candidate = measured.min(WRAP_CANDIDATE_CAP);
    if shared >= candidate {
        return explicit_left_width(state, left_id)
            .unwrap_or_else(|| assign_left_width(state, left_id, shared));
    }
    let text = crate::render::strip_wow_markup(left);
    let starts = fonts.measure_wrap_starts(&text, face, candidate);
    let Some(width) = wrapped_segment_width(fonts, &text, &starts, face) else {
        return shared;
    };
    assign_left_width(state, left_id, width.max(shared))
}

/// The width that Lua or an earlier layout gave the left text. A row that needs no refinement keeps it.
fn explicit_left_width(state: &SimState, left_id: Option<u64>) -> Option<f32> {
    left_id
        .and_then(|id| state.widgets.get(id))
        .filter(|frame| frame.width > 0.0 && !frame.width_is_text_auto)
        .map(|frame| frame.width)
}

/// Give the left text of a wrapped row its width. Only a changed width is written.
fn assign_left_width(state: &mut SimState, left_id: Option<u64>, width: f32) -> f32 {
    let is_set = |frame: &crate::widget::Frame| frame.width == width && !frame.width_is_text_auto;
    if let Some(id) = left_id.filter(|&id| !state.widgets.get(id).is_some_and(is_set)) {
        if let Some(frame) = state.widgets.get_mut_visual(id) {
            frame.width = width;
            frame.width_is_text_auto = false;
        }
        state.widgets.mark_rect_dirty(id);
    }
    width
}

fn wrapped_segment_width(
    fonts: &mut WowFontSystem,
    text: &str,
    starts: &[usize],
    face: &TextFace<'_>,
) -> Option<f32> {
    let starts = &starts[..starts.len().min(MAX_WRAP_STARTS)];
    if starts.is_empty() {
        return None;
    }
    Some(
        starts
            .iter()
            .enumerate()
            .map(|(index, &start)| {
                let end = starts.get(index + 1).copied().unwrap_or(text.len());
                fonts.measure_markup_width(&text[start..end], face)
            })
            .fold(0.0, f32::max),
    )
}

fn attachment_width(state: &SimState, td: &TooltipData, row: usize) -> f32 {
    let gap = crate::lua_api::tooltip::wrath_texture_gap(state.screen_width, state.screen_height);
    td.wrath_texture_rows
        .iter()
        .rev()
        .find(|(index, _)| *index == row)
        .and_then(|(_, id)| state.widgets.get(*id))
        .map_or(0.0, |frame| frame.width + gap)
}
