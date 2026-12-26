//! Wrath's ordered left-string width refinement, using simulator font metrics.

use super::{
    tooltip_column_gap, tooltip_face, tooltip_line_font_size, tooltip_line_rule,
    tooltip_text_insets,
};
use crate::lua_api::SimState;
use crate::lua_api::tooltip::{TooltipData, TooltipLine};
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
        let face = tooltip_face(tooltip_line_font_size(index), rule);
        let left_id = td.left_line_ids.get(index).copied();
        let left_width = refine_left_width(state, left_id, line, width, fonts, &face);
        let extra = attachment_width(state, &td, index);
        width = width.max(left_width + extra);
        let wrap_width = line.wrap.then_some(left_width);
        height += fonts.measure_markup_height(&line.left_text, &face, wrap_width, 0.0);
        if index > 0 {
            height += td.line_spacing.unwrap_or(ROW_GAP);
        }
    }
    let insets = tooltip_text_insets();
    (
        width + insets.left + insets.right,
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
        .fold(td.min_width, |width, (index, line)| {
            let face = tooltip_face(tooltip_line_font_size(index), rule);
            let left = fonts.measure_markup_width(&line.left_text, &face);
            let right = line
                .right_text
                .as_deref()
                .map_or(0.0, |text| fonts.measure_markup_width(text, &face));
            let gap = tooltip_column_gap(&line.left_text, line.right_text.as_deref(), 1.0);
            width.max(left + right + gap + attachment_width(state, td, index))
        })
}

fn refine_left_width(
    state: &mut SimState,
    left_id: Option<u64>,
    line: &TooltipLine,
    shared: f32,
    fonts: &mut WowFontSystem,
    face: &TextFace<'_>,
) -> f32 {
    let measured = fonts.measure_markup_width(&line.left_text, face);
    if !line.wrap {
        return measured;
    }
    let candidate = measured.min(WRAP_CANDIDATE_CAP);
    if shared >= candidate {
        return left_id
            .and_then(|id| state.widgets.get(id))
            .map_or(shared, |frame| frame.width);
    }
    let text = crate::render::strip_wow_markup(&line.left_text);
    let starts = fonts.measure_wrap_starts(&text, face, candidate);
    let Some(width) = wrapped_segment_width(fonts, &text, &starts, face) else {
        return shared;
    };
    let width = width.max(shared);
    if let Some(id) = left_id {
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
