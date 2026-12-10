//! Tooltip visual rendering — sizing, data collection, and quad emission.

mod wrath;

use std::collections::HashMap;
use std::sync::OnceLock;

use iced::{Point, Rectangle, Size};

use crate::atlas::{NineSliceAtlasInfo, get_nine_slice_atlas_info};
use crate::lua_api::SimState;
use crate::lua_api::tooltip::{
    TOOLTIP_TEXTURE_REGION_RIGHT, attachment_overflow, attachment_width_groups,
};
use crate::render::QuadBatch;
use crate::render::font::WowFontSystem;
use crate::render::glyph::{
    GlyphAtlas, InlineTextRequest, InlineTextRun, emit_inline_markup_quads, emit_text_quads,
};
use crate::render::shader::GLYPH_ATLAS_TEX_INDEX;
use crate::widget::{TextJustify, TextOutline};

/// Cached nine-slice atlas info for the default tooltip border.
fn tooltip_nine_slice() -> Option<&'static NineSliceAtlasInfo> {
    static CACHE: OnceLock<Option<NineSliceAtlasInfo>> = OnceLock::new();
    CACHE
        .get_or_init(|| get_nine_slice_atlas_info("Tooltip"))
        .as_ref()
}

const TOOLTIP_PADDING_H: f32 = 12.0;
const TOOLTIP_PADDING_V: f32 = 12.0;
const TOOLTIP_LINE_SPACING: f32 = 2.0;
const TOOLTIP_HEADER_FONT_SIZE: f32 = 14.0;
const TOOLTIP_BODY_FONT_SIZE: f32 = 12.0;
const DOUBLE_LINE_GAP: f32 = 20.0;
// Local UI value, clean-room wow-tooltip-units-12340-facts.md, revision0e4e9fe0.
const WRATH_DOUBLE_LINE_GAP: f32 = 38.400002;
const TOOLTIP_CENTER_OVERLAP: f32 = 4.0;

/// Pre-collected tooltip render data for a single tooltip frame.
pub struct TooltipRenderData {
    pub lines: Vec<TooltipLineRender>,
    pub line_spacing: f32,
    pub left_text_offsets: Vec<Option<[f32; 2]>>,
    pub right_text_offsets: Vec<Option<f32>>,
}

/// A single line ready for rendering.
pub struct TooltipLineRender {
    pub left_text: String,
    pub left_hidden: bool,
    pub left_color: [f32; 4],
    pub left_segments: Vec<TooltipTextSegmentRender>,
    pub right_text: Option<String>,
    pub right_color: [f32; 4],
    pub right_segments: Vec<TooltipTextSegmentRender>,
    pub font_size: f32,
    pub wrap: bool,
    /// Measured height for this line (accounts for word-wrap).
    pub measured_height: f32,
    /// Retail/PTR assigned width of a wrapped left FontString, which excludes
    /// the row inset and attachment reservation (WM63 L23).
    pub left_width: Option<f32>,
}

pub struct TooltipTextSegmentRender {
    pub text: String,
    pub color: [f32; 4],
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct TooltipTextInsets {
    left: f32,
    right: f32,
    top: f32,
    bottom: f32,
}

/// Resolve layout geometry, preserving legacy-profile tooltip measurement.
pub fn prepare_tooltip_layout(state: &mut SimState, font_system: &mut WowFontSystem) -> Vec<u64> {
    if !matches!(
        crate::client_profile::ACTIVE,
        crate::client_profile::ClientProfile::Retail | crate::client_profile::ClientProfile::Ptr
    ) {
        measure_legacy_tooltip_sizes(state, font_system);
    }
    let roots = state.widgets.pending_layout_roots();
    state.ensure_layout_rects();
    roots
}

fn measure_legacy_tooltip_sizes(state: &mut SimState, font_system: &mut WowFontSystem) {
    let tooltip_ids: Vec<u64> = state.tooltips.keys().copied().collect();
    for id in tooltip_ids {
        let (has_render_content, visible) = {
            let td = match state.tooltips.get(&id) {
                Some(td) => td,
                None => continue,
            };
            let visible = state.widgets.get(id).map(|f| f.visible).unwrap_or(false);
            (tooltip_has_render_content(td), visible)
        };
        if !has_render_content || !visible {
            continue;
        }
        let (width, height) = measure_tooltip(state, id, font_system);
        let changed = if let Some(frame) = state.widgets.get_mut_visual(id) {
            let changed = frame.width != width || frame.height != height;
            frame.width = width;
            frame.height = height;
            changed
        } else {
            false
        };
        if changed {
            state.widgets.mark_rect_dirty(id);
        }
    }
}

/// Measure a tooltip's required width and height from its lines.
///
/// Two-pass approach: first determine width from non-wrapping lines,
/// then measure wrapped lines' heights against that width.
pub(crate) fn measure_tooltip(
    state: &mut SimState,
    id: u64,
    font_system: &mut WowFontSystem,
) -> (f32, f32) {
    if crate::client_profile::ACTIVE == crate::client_profile::ClientProfile::Wrath {
        return wrath::measure_tooltip(state, id, font_system);
    }
    if matches!(
        crate::client_profile::ACTIVE,
        crate::client_profile::ClientProfile::Retail | crate::client_profile::ClientProfile::Ptr
    ) {
        return measure_native_tooltip(state, id, font_system);
    }
    let td = match state.tooltips.get(&id) {
        Some(td) => td,
        None => return (0.0, 0.0),
    };

    let line_spacing = td.line_spacing.unwrap_or(TOOLTIP_LINE_SPACING);

    // Pass 1: determine content width from non-wrapping lines.
    let content_width = measure_tooltip_content_width(td, &state.widgets, font_system);

    // Pass 2: sum line heights, using text measurement for wrapped lines.
    let mut total_height: f32 = 0.0;
    for (i, line) in td.lines.iter().enumerate() {
        let native = matches!(
            crate::client_profile::ACTIVE,
            crate::client_profile::ClientProfile::Retail
                | crate::client_profile::ClientProfile::Ptr
        );
        if native && td.left_line_is_hidden(&state.widgets, i) {
            continue;
        }
        let font_size = tooltip_line_font_size(i);
        let line_height = if line.wrap && !line.left_text.is_empty() {
            measure_tooltip_text_height(
                font_system,
                &line.left_text,
                font_size,
                Some(content_width),
            )
        } else {
            legacy_line_height(
                font_system,
                &line.left_text,
                line.right_text.as_deref(),
                font_size,
            )
        };
        if (native && total_height > 0.0) || (!native && i > 0) {
            total_height += line_spacing;
        }
        total_height += line_height;
    }

    let (horizontal_padding, vertical_padding) = if matches!(
        crate::client_profile::ACTIVE,
        crate::client_profile::ClientProfile::Retail | crate::client_profile::ClientProfile::Ptr
    ) {
        td.native_outer_padding()
    } else {
        let insets = tooltip_text_insets();
        (insets.left + insets.right, insets.top + insets.bottom)
    };
    (
        content_width + horizontal_padding,
        total_height + vertical_padding,
    )
}

fn measure_native_tooltip(state: &mut SimState, id: u64, fonts: &mut WowFontSystem) -> (f32, f32) {
    let Some(td) = state.tooltips.get(&id).cloned() else {
        return (0.0, 0.0);
    };
    // WM63 L23 and WM84: each row reserves its stored inset and attachment widths.
    let mut reservations: Vec<_> = td
        .lines
        .iter()
        .map(|line| attachment_width_groups(line.attachments()))
        .collect();
    let rows = native_tooltip_width_rows(state, &td, &reservations, fonts);
    let wrap_fonts = native_tooltip_wrap_fonts(state, &td);
    let wrap_texts = native_tooltip_wrap_texts(state, &td);
    // WM63 L23: choose the capped width, then shrink it to fitted wrapped rows.
    let width = select_native_tooltip_width(&td, &rows, &wrap_fonts, &wrap_texts, fonts);
    let height = measure_native_tooltip_rows(state, &td, width, &rows, fonts, &mut reservations);
    if let Some(tooltip) = state.tooltips.get_mut(&id) {
        tooltip.row_reservations = reservations;
    }
    let (horizontal, vertical) = td.native_outer_padding();
    (width + horizontal, height + vertical)
}

fn select_native_tooltip_width(
    td: &crate::lua_api::tooltip::TooltipData,
    rows: &[crate::lua_api::tooltip::TooltipWidthRow],
    wrap_fonts: &[(Option<String>, f32, f32)],
    wrap_texts: &[String],
    fonts: &mut WowFontSystem,
) -> f32 {
    td.select_content_width(rows, |index, assigned| {
        let (font, size, scale) = &wrap_fonts[index];
        fonts.measure_fitted_text_width(
            &wrap_texts[index],
            font.as_deref(),
            *size,
            assigned / scale,
        ) * scale
    })
}

fn native_tooltip_width_rows(
    state: &SimState,
    td: &crate::lua_api::tooltip::TooltipData,
    reservations: &[crate::lua_api::tooltip::TooltipRowReservation],
    fonts: &mut WowFontSystem,
) -> Vec<crate::lua_api::tooltip::TooltipWidthRow> {
    td.lines
        .iter()
        .enumerate()
        .map(|(index, line)| crate::lua_api::tooltip::TooltipWidthRow {
            reserved: line.inset + reservations[index].width(),
            left: native_line_width(state, td, index, false, &line.left_text, fonts),
            right: line.right_text.as_deref().map_or(0.0, |text| {
                native_line_width(state, td, index, true, text, fonts)
            }),
            hidden: td.left_line_is_hidden(&state.widgets, index),
        })
        .collect()
}

fn native_tooltip_wrap_fonts(
    state: &SimState,
    td: &crate::lua_api::tooltip::TooltipData,
) -> Vec<(Option<String>, f32, f32)> {
    (0..td.lines.len())
        .map(|index| {
            let (font, size, scale, _, _) = native_line_font(state, td, index, false);
            (font, size, scale)
        })
        .collect()
}

fn native_tooltip_wrap_texts(
    state: &SimState,
    td: &crate::lua_api::tooltip::TooltipData,
) -> Vec<String> {
    (0..td.lines.len())
        .map(|index| native_line_text(state, td, index, false, &td.lines[index].left_text))
        .collect()
}

fn measure_native_tooltip_rows(
    state: &mut SimState,
    td: &crate::lua_api::tooltip::TooltipData,
    width: f32,
    rows: &[crate::lua_api::tooltip::TooltipWidthRow],
    fonts: &mut WowFontSystem,
    reservations: &mut [crate::lua_api::tooltip::TooltipRowReservation],
) -> f32 {
    let mut height = 0.0;
    for (index, line) in td.lines.iter().enumerate() {
        let Some(row_height) = measure_native_tooltip_row(
            state,
            td,
            line,
            index,
            width,
            &rows[index],
            fonts,
            &mut reservations[index],
        ) else {
            continue;
        };
        if height > 0.0 {
            height += td.line_spacing.unwrap_or(TOOLTIP_LINE_SPACING);
        }
        height += row_height;
    }
    height
}

fn measure_native_tooltip_row(
    state: &mut SimState,
    td: &crate::lua_api::tooltip::TooltipData,
    line: &crate::lua_api::tooltip::TooltipLine,
    index: usize,
    width: f32,
    row: &crate::lua_api::tooltip::TooltipWidthRow,
    fonts: &mut WowFontSystem,
    reservation: &mut crate::lua_api::tooltip::TooltipRowReservation,
) -> Option<f32> {
    let wrapped = td.row_wraps(index);
    let wrap_width = (width - row.reserved).max(0.0);
    if wrapped {
        set_native_tooltip_wrap_width(state, td, index, wrap_width);
    }
    if row.hidden {
        return None;
    }
    let measured = measure_native_left_text(state, td, line, index, wrapped, wrap_width, fonts);
    reservation.left_text_size = Some([wrap_width, measured]);
    let right = native_right_text_height(state, td, index, fonts);
    let (top, bottom) = attachment_overflow(line.attachments(), measured, right);
    reservation.top = top;
    reservation.bottom = bottom;
    Some(measured + top + bottom)
}

fn set_native_tooltip_wrap_width(
    state: &mut SimState,
    td: &crate::lua_api::tooltip::TooltipData,
    index: usize,
    wrap_width: f32,
) {
    if let Some(line_id) = td.left_line_ids.get(index).copied() {
        if let Some(frame) = state.widgets.get_mut_visual(line_id) {
            frame.width = wrap_width;
            frame.width_is_text_auto = false;
        }
        state.widgets.mark_rect_dirty(line_id);
    }
}

fn measure_native_left_text(
    state: &mut SimState,
    td: &crate::lua_api::tooltip::TooltipData,
    line: &crate::lua_api::tooltip::TooltipLine,
    index: usize,
    wrapped: bool,
    wrap_width: f32,
    fonts: &mut WowFontSystem,
) -> f32 {
    let (font, size, scale, spacing, smooth) = native_line_font(state, td, index, false);
    let text = native_line_markup(state, td, index, false, &line.left_text);
    let measured = fonts.measure_markup_height(
        text,
        font.as_deref(),
        size,
        wrapped.then_some(wrap_width / scale),
        spacing,
        smooth,
    ) * scale;
    update_native_tooltip_line_height(state, td, index, measured);
    measured
}

fn update_native_tooltip_line_height(
    state: &mut SimState,
    td: &crate::lua_api::tooltip::TooltipData,
    index: usize,
    measured: f32,
) {
    if let Some(line_id) = td.left_line_ids.get(index).copied() {
        if let Some(frame) = state.widgets.get_mut_visual(line_id) {
            frame.height = measured;
            frame.height_is_text_auto = true;
        }
        state.widgets.mark_rect_dirty(line_id);
    }
}

/// Measured height of a row's right text, used only by right-region
/// attachments (WM84 section 1). A missing right text object contributes zero.
fn native_right_text_height(
    state: &SimState,
    td: &crate::lua_api::tooltip::TooltipData,
    index: usize,
    fonts: &mut WowFontSystem,
) -> f32 {
    let line = &td.lines[index];
    let selects_right = line
        .attachments()
        .iter()
        .any(|attachment| attachment.region == TOOLTIP_TEXTURE_REGION_RIGHT);
    let Some(right_text) = line.right_text.as_deref().filter(|_| selects_right) else {
        return 0.0;
    };
    if td.right_line_is_hidden(&state.widgets, index) {
        return 0.0;
    }
    let (font, size, scale, spacing, smooth) = native_line_font(state, td, index, true);
    let text = native_line_markup(state, td, index, true, right_text);
    fonts.measure_markup_height(text, font.as_deref(), size, None, spacing, smooth) * scale
}

fn native_line_font(
    state: &SimState,
    td: &crate::lua_api::tooltip::TooltipData,
    index: usize,
    right: bool,
) -> (Option<String>, f32, f32, f32, bool) {
    let ids = if right {
        &td.right_line_ids
    } else {
        &td.left_line_ids
    };
    ids.get(index)
        .and_then(|id| state.widgets.get(*id))
        .map(|frame| {
            (
                frame.font.clone(),
                frame.font_size,
                (frame.text_scale as f32).max(f32::MIN_POSITIVE),
                frame.text_line_spacing,
                frame.font_string_smooth_scaling,
            )
        })
        .unwrap_or((None, tooltip_line_font_size(index), 1.0, 0.0, false))
}

fn native_line_text(
    state: &SimState,
    td: &crate::lua_api::tooltip::TooltipData,
    index: usize,
    right: bool,
    fallback: &str,
) -> String {
    tooltip_visible_text(native_line_markup(state, td, index, right, fallback))
}

/// The line's text with its escapes, from its FontString when it has one.
fn native_line_markup<'a>(
    state: &'a SimState,
    td: &crate::lua_api::tooltip::TooltipData,
    index: usize,
    right: bool,
    fallback: &'a str,
) -> &'a str {
    let ids = if right {
        &td.right_line_ids
    } else {
        &td.left_line_ids
    };
    ids.get(index)
        .and_then(|id| state.widgets.get(*id))
        .and_then(|frame| frame.text.as_deref())
        .unwrap_or(fallback)
}

fn native_line_width(
    state: &SimState,
    td: &crate::lua_api::tooltip::TooltipData,
    index: usize,
    right: bool,
    text: &str,
    fonts: &mut WowFontSystem,
) -> f32 {
    if if right {
        td.right_line_is_hidden(&state.widgets, index)
    } else {
        td.left_line_is_hidden(&state.widgets, index)
    } {
        return 0.0;
    }
    let (font, size, scale, _, _) = native_line_font(state, td, index, right);
    let text = native_line_markup(state, td, index, right, text);
    fonts.measure_markup_width(text, font.as_deref(), size) * scale
}

fn tooltip_column_gap(left: &str, right: Option<&str>, effective_scale: f32) -> f32 {
    if crate::client_profile::ACTIVE != crate::client_profile::ClientProfile::Wrath {
        return DOUBLE_LINE_GAP;
    }
    // Wrath AddDoubleLine shows each column only for nonempty text.
    if left.is_empty() || right.is_none_or(str::is_empty) {
        0.0
    } else {
        WRATH_DOUBLE_LINE_GAP * effective_scale
    }
}

/// Measure the content width from non-wrapping tooltip lines.
/// Wrapping lines don't contribute to width — they wrap within it.
fn measure_tooltip_content_width(
    td: &crate::lua_api::tooltip::TooltipData,
    widgets: &crate::widget::WidgetRegistry,
    font_system: &mut WowFontSystem,
) -> f32 {
    let mut max_width: f32 = td.min_width;
    let mut wrapped_only_max_width: f32 = 0.0;
    let mut measured_non_wrapped_line = false;
    if tooltip_has_wrapped_lines(td) {
        max_width = max_width.max(tooltip_wrapped_min_width(td));
    }
    for (i, line) in td.lines.iter().enumerate() {
        let font_size = tooltip_line_font_size(i);
        let native = matches!(
            crate::client_profile::ACTIVE,
            crate::client_profile::ClientProfile::Retail
                | crate::client_profile::ClientProfile::Ptr
        );
        let left_w = if native && td.left_line_is_hidden(widgets, i) {
            0.0
        } else {
            measure_tooltip_text_width(font_system, &line.left_text, font_size)
        };
        let right_w = if native && td.right_line_is_hidden(widgets, i) {
            0.0
        } else {
            line.right_text
                .as_ref()
                .map(|t| measure_tooltip_text_width(font_system, t, font_size))
                .unwrap_or(0.0)
        };
        let line_width = if right_w > 0.0 {
            left_w
                + right_w
                + if native && left_w == 0.0 {
                    0.0
                } else {
                    td.double_column_reservation(line)
                }
        } else {
            left_w
        };
        let has_width_text =
            tooltip_line_has_width_text(line) && (!native || left_w > 0.0 || right_w > 0.0);
        if line.wrap && td.shrink_to_fit_wrapped {
            if has_width_text {
                wrapped_only_max_width = wrapped_only_max_width.max(line_width);
            }
            continue;
        }
        if !has_width_text {
            continue;
        }
        measured_non_wrapped_line = true;
        max_width = max_width.max(line_width);
    }
    if !measured_non_wrapped_line {
        max_width = max_width.max(wrapped_only_max_width);
    }
    max_width
}

fn tooltip_wrapped_min_width(td: &crate::lua_api::tooltip::TooltipData) -> f32 {
    td.custom_word_wrap_min_width
        .or(td.data_word_wrap_min_width)
        .unwrap_or(0.0)
}

fn tooltip_has_wrapped_lines(td: &crate::lua_api::tooltip::TooltipData) -> bool {
    td.lines.iter().any(|line| line.wrap)
}

fn tooltip_line_has_width_text(line: &crate::lua_api::tooltip::TooltipLine) -> bool {
    !tooltip_visible_text(&line.left_text).trim().is_empty()
        || line
            .right_text
            .as_ref()
            .is_some_and(|text| !tooltip_visible_text(text).trim().is_empty())
}

fn measure_tooltip_text_width(font_system: &mut WowFontSystem, text: &str, font_size: f32) -> f32 {
    font_system.measure_markup_width(text, None, font_size)
}

/// Height of an unwrapped legacy tooltip line: `ceil(1.2 × font size)`, or
/// more when an inline icon on either side is taller.
fn legacy_line_height(
    font_system: &mut WowFontSystem,
    left: &str,
    right: Option<&str>,
    font_size: f32,
) -> f32 {
    let line_height = (font_size * 1.2).ceil();
    [Some(left), right]
        .into_iter()
        .flatten()
        .filter(|text| crate::render::inline_markup::has_inline_icons(text))
        .map(|text| font_system.measure_markup_height(text, None, font_size, None, 0.0, false))
        .fold(line_height, f32::max)
}

fn measure_tooltip_text_height(
    font_system: &mut WowFontSystem,
    text: &str,
    font_size: f32,
    wrap_width: Option<f32>,
) -> f32 {
    font_system.measure_markup_height(text, None, font_size, wrap_width, 0.0, false)
}

fn tooltip_visible_text(text: &str) -> String {
    crate::render::strip_wow_markup(text)
}

/// Collect render data for all visible tooltips with lines.
pub fn collect_tooltip_data(state: &SimState) -> HashMap<u64, TooltipRenderData> {
    let mut result = HashMap::new();
    for (&id, td) in &state.tooltips {
        let Some(alpha) = tooltip_alpha(state, id, td) else {
            continue;
        };
        let lines = collect_tooltip_lines(td, &state.widgets, alpha);
        let line_spacing = td.line_spacing.unwrap_or(TOOLTIP_LINE_SPACING);
        result.insert(
            id,
            TooltipRenderData {
                lines,
                line_spacing,
                left_text_offsets: (0..td.lines.len())
                    .map(|index| left_text_anchor_offset(state, id, td, index))
                    .collect(),
                right_text_offsets: (0..td.lines.len())
                    .map(|index| right_text_anchor_offset(state, td, index))
                    .collect(),
            },
        );
    }
    result
}

fn left_text_anchor_offset(
    state: &SimState,
    tooltip_id: u64,
    td: &crate::lua_api::tooltip::TooltipData,
    index: usize,
) -> Option<[f32; 2]> {
    use crate::widget::AnchorPoint;

    if td.anchored_left_lines <= index {
        return None;
    }
    let id = *td.left_line_ids.get(index)?;
    let frame = state.widgets.get(id)?;
    let (previous, relative_point) = if index == 0 {
        (tooltip_id, AnchorPoint::Top)
    } else {
        (*td.left_line_ids.get(index - 1)?, AnchorPoint::Bottom)
    };
    let top = frame.anchors.iter().find(|anchor| {
        anchor.point == AnchorPoint::Top
            && anchor.relative_point == relative_point
            && anchor.relative_to_id == Some(previous as usize)
    })?;
    let left = frame.anchors.iter().find(|anchor| {
        anchor.point == AnchorPoint::Left
            && anchor.relative_point == AnchorPoint::Left
            && anchor.relative_to_id == Some(tooltip_id as usize)
    })?;
    Some([left.x_offset, -top.y_offset])
}

fn right_text_anchor_offset(
    state: &SimState,
    td: &crate::lua_api::tooltip::TooltipData,
    index: usize,
) -> Option<f32> {
    use crate::widget::AnchorPoint;

    let left_id = *td.left_line_ids.get(index)?;
    let right_id = *td.right_line_ids.get(index)?;
    let frame = state.widgets.get(right_id)?;
    frame
        .anchors
        .iter()
        .find(|anchor| {
            anchor.point == AnchorPoint::Right
                && anchor.relative_point == AnchorPoint::Left
                && anchor.relative_to_id == Some(left_id as usize)
                && anchor.y_offset == 0.0
        })
        .map(|anchor| anchor.x_offset)
}

fn tooltip_alpha(
    state: &SimState,
    id: u64,
    td: &crate::lua_api::tooltip::TooltipData,
) -> Option<f32> {
    if !tooltip_has_render_content(td) {
        return None;
    }

    let frame = state.widgets.get(id)?;
    if !frame.visible {
        return None;
    }

    Some(frame.alpha)
}

fn tooltip_has_render_content(td: &crate::lua_api::tooltip::TooltipData) -> bool {
    !td.lines.is_empty() || td.allow_show_with_no_lines
}

fn collect_tooltip_lines(
    td: &crate::lua_api::tooltip::TooltipData,
    widgets: &crate::widget::WidgetRegistry,
    alpha: f32,
) -> Vec<TooltipLineRender> {
    td.lines
        .iter()
        .enumerate()
        .map(|(i, line)| {
            let native = matches!(
                crate::client_profile::ACTIVE,
                crate::client_profile::ClientProfile::Retail
                    | crate::client_profile::ClientProfile::Ptr
            );
            let mut render = tooltip_line_render(
                i,
                line,
                alpha,
                native && td.left_line_is_hidden(widgets, i),
                native && td.right_line_is_hidden(widgets, i),
            );
            if native {
                apply_native_row_geometry(td, widgets, i, &mut render);
            }
            render
        })
        .collect()
}

fn apply_native_row_geometry(
    td: &crate::lua_api::tooltip::TooltipData,
    widgets: &crate::widget::WidgetRegistry,
    index: usize,
    render: &mut TooltipLineRender,
) {
    render.wrap |= td.force_min_width;
    if let Some(frame) = td.left_line_ids.get(index).and_then(|id| widgets.get(*id)) {
        render.font_size = frame.font_size * frame.text_scale as f32;
        render.measured_height = frame.height;
        render.left_width = render.wrap.then_some(frame.width);
        return;
    }
    // A tooltip can have a measured row but no materialized FontString.
    // Do not re-wrap that row against the narrower legacy paint insets.
    if let Some([width, height]) = td.row_reservation(index).left_text_size {
        render.left_width = render.wrap.then_some(width);
        render.measured_height = height;
    }
}

fn tooltip_line_render(
    index: usize,
    line: &crate::lua_api::tooltip::TooltipLine,
    alpha: f32,
    left_hidden: bool,
    right_hidden: bool,
) -> TooltipLineRender {
    let left_color = [
        line.left_color.0,
        line.left_color.1,
        line.left_color.2,
        alpha,
    ];
    let right_color = [
        line.right_color.0,
        line.right_color.1,
        line.right_color.2,
        alpha,
    ];
    TooltipLineRender {
        left_text: line.left_text.clone(),
        left_hidden,
        left_color,
        left_segments: tooltip_text_segment_renders(&line.left_segments, alpha),
        right_text: if right_hidden {
            None
        } else {
            line.right_text.clone()
        },
        right_color,
        right_segments: tooltip_text_segment_renders(&line.right_segments, alpha),
        font_size: tooltip_line_font_size(index),
        wrap: line.wrap,
        measured_height: (tooltip_line_font_size(index) * 1.2).ceil(),
        left_width: None,
    }
}

fn tooltip_text_segment_renders(
    segments: &[crate::lua_api::tooltip::TooltipTextSegment],
    alpha: f32,
) -> Vec<TooltipTextSegmentRender> {
    segments
        .iter()
        .map(|segment| TooltipTextSegmentRender {
            text: segment.text.clone(),
            color: [segment.color.0, segment.color.1, segment.color.2, alpha],
        })
        .collect()
}

fn tooltip_line_font_size(index: usize) -> f32 {
    if index == 0 {
        TOOLTIP_HEADER_FONT_SIZE
    } else {
        TOOLTIP_BODY_FONT_SIZE
    }
}

/// Emit quads for a GameTooltip frame: background, border, and text lines.
pub fn build_tooltip_quads(
    tooltip: TooltipRender<'_>,
    text_ctx: &mut Option<(&mut WowFontSystem, &mut GlyphAtlas)>,
) {
    let data = tooltip.tooltip_data.and_then(|map| map.get(&tooltip.id));
    let Some(data) = data else { return };

    if tooltip.draw_background {
        emit_tooltip_background(tooltip.batch, tooltip.bounds, tooltip.eff_alpha);
    } else {
        emit_tooltip_center_fill(tooltip.batch, tooltip.bounds, tooltip.eff_alpha);
    }

    let Some((font_sys, glyph_atlas)) = text_ctx else {
        return;
    };
    let mut text_renderer = TooltipTextRenderer {
        batch: tooltip.batch,
        font_sys,
        glyph_atlas,
    };
    emit_tooltip_lines(&mut text_renderer, data, tooltip.bounds, tooltip.eff_scale);
}

/// Render tooltip background: nine-slice border with black fill, or solid fallback.
fn emit_tooltip_background(batch: &mut QuadBatch, bounds: Rectangle, alpha: f32) {
    if let Some(ns) = tooltip_nine_slice() {
        let center = [0.0, 0.0, 0.0, alpha];
        super::nine_slice::emit_nine_slice_with_center_color(batch, bounds, ns, alpha, center, 4.0);
    } else {
        batch.push_solid(bounds, [0.0, 0.0, 0.0, alpha]);
        batch.push_border(bounds, 1.0, [0.6, 0.5, 0.15, alpha]);
    }
}

fn emit_tooltip_center_fill(batch: &mut QuadBatch, bounds: Rectangle, alpha: f32) {
    let center_color = [0.0, 0.0, 0.0, alpha];
    let Some(ns) = tooltip_nine_slice() else {
        batch.push_solid(bounds, center_color);
        return;
    };

    let x = bounds.x + ns.corner_tl.width as f32;
    let y = bounds.y + ns.corner_tl.height as f32;
    let width = bounds.width - ns.corner_tl.width as f32 - ns.corner_tr.width as f32;
    let height = bounds.height - ns.corner_tl.height as f32 - ns.corner_bl.height as f32;
    if width > 0.0 && height > 0.0 {
        batch.push_solid(
            Rectangle::new(Point::new(x, y), Size::new(width, height)),
            center_color,
        );
    }
}

/// Render tooltip text lines with wrapping-aware height measurement.
fn emit_tooltip_lines(
    text_renderer: &mut TooltipTextRenderer<'_>,
    data: &TooltipRenderData,
    bounds: Rectangle,
    eff_scale: f32,
) {
    let insets = scaled_tooltip_text_insets(eff_scale);
    let content_x = bounds.x + insets.left;
    let content_width = bounds.width - insets.left - insets.right;
    let mut y = bounds.y + insets.top;
    let mut left_bottom = Some(bounds.y);

    for (index, line) in data.lines.iter().enumerate() {
        let font_size = scaled_tooltip_font_size(line.font_size, eff_scale);
        let line_height = if matches!(
            crate::client_profile::ACTIVE,
            crate::client_profile::ClientProfile::Retail
                | crate::client_profile::ClientProfile::Ptr
        ) {
            line.measured_height * eff_scale
        } else if line.wrap && !line.left_text.is_empty() {
            text_renderer.font_sys.measure_text_height(
                &line.left_text,
                None,
                font_size,
                Some(content_width),
                0.0,
                false,
            )
        } else {
            legacy_line_height(
                text_renderer.font_sys,
                &line.left_text,
                line.right_text.as_deref(),
                line.font_size,
            ) * eff_scale
        };

        let left_origin = if matches!(
            crate::client_profile::ACTIVE,
            crate::client_profile::ClientProfile::Retail
                | crate::client_profile::ClientProfile::Ptr
        ) {
            left_bottom
                .zip(data.left_text_offsets.get(index).copied().flatten())
                .map(|(previous_bottom, offset)| {
                    Point::new(
                        bounds.x + offset[0] * eff_scale,
                        previous_bottom + offset[1] * eff_scale,
                    )
                })
        } else {
            None
        };
        left_bottom = left_origin.map(|origin| origin.y + line_height);
        emit_tooltip_line(
            text_renderer,
            line,
            TooltipLinePlacement {
                x: content_x,
                y,
                width: content_width,
                height: line_height,
            },
            eff_scale,
            left_origin,
            data.right_text_offsets
                .get(index)
                .copied()
                .flatten()
                .map(|offset| offset * eff_scale),
        );

        y += line_height + data.line_spacing * eff_scale;
    }
}

fn tooltip_text_insets() -> TooltipTextInsets {
    match tooltip_nine_slice() {
        Some(ns) => TooltipTextInsets {
            left: TOOLTIP_PADDING_H + tooltip_center_inset(ns.corner_tl.width),
            right: TOOLTIP_PADDING_H + tooltip_center_inset(ns.corner_tr.width),
            top: TOOLTIP_PADDING_V + tooltip_center_inset(ns.corner_tl.height),
            bottom: TOOLTIP_PADDING_V + tooltip_center_inset(ns.corner_bl.height),
        },
        None => TooltipTextInsets {
            left: TOOLTIP_PADDING_H,
            right: TOOLTIP_PADDING_H,
            top: TOOLTIP_PADDING_V,
            bottom: TOOLTIP_PADDING_V,
        },
    }
}

fn scaled_tooltip_text_insets(eff_scale: f32) -> TooltipTextInsets {
    let insets = tooltip_text_insets();
    TooltipTextInsets {
        left: insets.left * eff_scale,
        right: insets.right * eff_scale,
        top: insets.top * eff_scale,
        bottom: insets.bottom * eff_scale,
    }
}

fn scaled_tooltip_font_size(font_size: f32, eff_scale: f32) -> f32 {
    font_size * eff_scale
}

fn tooltip_center_inset(piece_extent: u32) -> f32 {
    (piece_extent as f32 - TOOLTIP_CENTER_OVERLAP).max(0.0)
}

pub struct TooltipRender<'a> {
    pub batch: &'a mut QuadBatch,
    pub bounds: Rectangle,
    pub tooltip_data: Option<&'a HashMap<u64, TooltipRenderData>>,
    pub id: u64,
    pub eff_alpha: f32,
    pub eff_scale: f32,
    pub draw_background: bool,
}

struct TooltipTextRenderer<'a> {
    batch: &'a mut QuadBatch,
    font_sys: &'a mut WowFontSystem,
    glyph_atlas: &'a mut GlyphAtlas,
}

impl TooltipTextRenderer<'_> {
    fn emit(
        &mut self,
        text: &str,
        bounds: Rectangle,
        justify: TextJustify,
        font_size: f32,
        color: [f32; 4],
        wrap: bool,
    ) {
        let run = TooltipTextRun {
            text,
            bounds,
            justify,
            font_size,
            color,
            wrap,
        };
        emit_tooltip_text_run(self.batch, self.font_sys, self.glyph_atlas, run);
    }
}

/// Emit quads for a single tooltip line (left text, optional right text).
fn emit_tooltip_line(
    tr: &mut TooltipTextRenderer<'_>,
    line: &TooltipLineRender,
    placement: TooltipLinePlacement,
    eff_scale: f32,
    left_origin: Option<Point>,
    right_offset: Option<f32>,
) {
    let font_size = scaled_tooltip_font_size(line.font_size, eff_scale);
    let right_width = line
        .right_text
        .as_ref()
        .map(|t| measure_tooltip_text_width(tr.font_sys, t, font_size));

    let gap = tooltip_column_gap(&line.left_text, line.right_text.as_deref(), eff_scale);
    let left_width = match (line.left_width, right_width) {
        (Some(assigned), _) => assigned * eff_scale,
        (None, Some(rw)) if rw > 0.0 => (placement.width - rw - gap).max(0.0),
        _ => placement.width,
    };
    let left_placement = if let Some(origin) = left_origin {
        TooltipLinePlacement {
            x: origin.x,
            y: origin.y,
            ..placement
        }
    } else {
        placement
    };
    if !line.left_hidden {
        emit_left_tooltip_text(tr, line, left_placement, left_width, font_size);
    }

    if let Some(ref right_text) = line.right_text {
        if let (Some(origin), Some(offset)) = (left_origin, right_offset) {
            let right_placement = TooltipLinePlacement {
                x: origin.x,
                y: origin.y,
                width: offset,
                ..placement
            };
            emit_right_tooltip_text(tr, line, right_placement, 0.0, right_text, font_size);
        } else {
            emit_right_tooltip_text(tr, line, placement, left_width, right_text, font_size);
        }
    }
}

fn emit_left_tooltip_text(
    tr: &mut TooltipTextRenderer<'_>,
    line: &TooltipLineRender,
    placement: TooltipLinePlacement,
    left_width: f32,
    font_size: f32,
) {
    let left_bounds = tooltip_line_bounds(placement.x, placement.y, left_width, placement.height);
    emit_tooltip_text_segments(
        tr,
        TooltipTextSegments {
            text: &line.left_text,
            segments: &line.left_segments,
            bounds: left_bounds,
            justify: TextJustify::Left,
            font_size,
            color: line.left_color,
            wrap: line.wrap,
            icon_scale: font_size / line.font_size,
        },
    );
}

fn emit_right_tooltip_text(
    tr: &mut TooltipTextRenderer<'_>,
    line: &TooltipLineRender,
    placement: TooltipLinePlacement,
    left_width: f32,
    right_text: &str,
    font_size: f32,
) {
    let effective_scale = font_size / line.font_size;
    let gap = tooltip_column_gap(&line.left_text, line.right_text.as_deref(), effective_scale);
    let right_x = placement.x + left_width + gap;
    let right_w = (placement.width - left_width - gap).max(0.0);
    let right_bounds = tooltip_line_bounds(right_x, placement.y, right_w, placement.height);
    emit_tooltip_text_segments(
        tr,
        TooltipTextSegments {
            text: right_text,
            segments: &line.right_segments,
            bounds: right_bounds,
            justify: TextJustify::Right,
            font_size,
            color: line.right_color,
            wrap: false,
            icon_scale: effective_scale,
        },
    );
}

#[derive(Clone, Copy)]
struct TooltipTextSegments<'a> {
    text: &'a str,
    segments: &'a [TooltipTextSegmentRender],
    bounds: Rectangle,
    justify: TextJustify,
    font_size: f32,
    color: [f32; 4],
    wrap: bool,
    /// Screen pixels per UI unit, for inline icon sizes.
    icon_scale: f32,
}

struct TooltipSegmentFlow {
    x: f32,
    y: f32,
    line_height: f32,
    right: f32,
}

fn emit_tooltip_text_segments(
    tr: &mut TooltipTextRenderer<'_>,
    segment_run: TooltipTextSegments<'_>,
) {
    if tooltip_text_has_inline_icons(segment_run) {
        emit_inline_tooltip_text(tr, segment_run);
        return;
    }
    if segment_run.segments.is_empty() {
        emit_unsegmented_tooltip_text(tr, segment_run);
        return;
    }

    let mut flow = tooltip_segment_flow(tr, segment_run);
    for segment in segment_run.segments {
        emit_tooltip_segment_chunks(tr, segment_run, segment, &mut flow);
    }
}

fn tooltip_text_has_inline_icons(segment_run: TooltipTextSegments<'_>) -> bool {
    use crate::render::inline_markup::has_inline_icons;
    if segment_run.segments.is_empty() {
        has_inline_icons(segment_run.text)
    } else {
        segment_run
            .segments
            .iter()
            .any(|segment| has_inline_icons(&segment.text))
    }
}

/// A line with `|T`/`|A` escapes: icons take room in the line, as in the
/// client, instead of being dropped with the other markup.
fn emit_inline_tooltip_text(
    tr: &mut TooltipTextRenderer<'_>,
    segment_run: TooltipTextSegments<'_>,
) {
    let runs: Vec<InlineTextRun<'_>> = if segment_run.segments.is_empty() {
        vec![InlineTextRun {
            text: segment_run.text,
            color: segment_run.color,
        }]
    } else {
        segment_run
            .segments
            .iter()
            .map(|segment| InlineTextRun {
                text: &segment.text,
                color: segment.color,
            })
            .collect()
    };
    let line_height = (segment_run.font_size * 1.2).ceil();
    let bounds = Rectangle::new(
        segment_run.bounds.position(),
        Size::new(
            segment_run.bounds.width,
            line_height.max(segment_run.bounds.height),
        ),
    );
    emit_inline_markup_quads(
        tr.batch,
        tr.font_sys,
        tr.glyph_atlas,
        &InlineTextRequest {
            runs: &runs,
            bounds,
            font_path: None,
            font_size: segment_run.font_size,
            icon_scale: segment_run.icon_scale,
            justify_h: segment_run.justify,
            justify_v: TextJustify::Left,
            word_wrap: segment_run.wrap,
            max_lines: 0,
            spacing: 0.0,
            smooth_scaling: false,
            glyph_tex_index: GLYPH_ATLAS_TEX_INDEX,
            shadow_color: None,
            shadow_offset: (0.0, 0.0),
            outline: TextOutline::None,
            alpha: segment_run.color[3],
        },
        false,
    );
}

fn emit_unsegmented_tooltip_text(
    tr: &mut TooltipTextRenderer<'_>,
    segment_run: TooltipTextSegments<'_>,
) {
    tr.emit(
        segment_run.text,
        segment_run.bounds,
        segment_run.justify,
        segment_run.font_size,
        segment_run.color,
        segment_run.wrap,
    );
}

fn tooltip_segment_flow(
    tr: &mut TooltipTextRenderer<'_>,
    segment_run: TooltipTextSegments<'_>,
) -> TooltipSegmentFlow {
    let line_height = (segment_run.font_size * 1.2).ceil();
    let total_width =
        measure_tooltip_segments_width(tr, segment_run.segments, segment_run.font_size);
    let x = tooltip_segment_start_x(
        segment_run.bounds,
        segment_run.justify,
        total_width,
        segment_run.wrap,
    );
    let right = segment_run.bounds.x + segment_run.bounds.width;

    TooltipSegmentFlow {
        x,
        y: segment_run.bounds.y,
        line_height,
        right,
    }
}

fn emit_tooltip_segment_chunks(
    tr: &mut TooltipTextRenderer<'_>,
    segment_run: TooltipTextSegments<'_>,
    segment: &TooltipTextSegmentRender,
    flow: &mut TooltipSegmentFlow,
) {
    for chunk in tooltip_segment_chunks(&segment.text, segment_run.wrap) {
        let chunk_width = tr
            .font_sys
            .measure_text_width(chunk, None, segment_run.font_size);
        if starts_wrapped_tooltip_segment_line(
            segment_run.wrap,
            chunk,
            flow.x,
            chunk_width,
            segment_run.bounds.x,
            flow.right,
        ) {
            flow.x = segment_run.bounds.x;
            flow.y += flow.line_height;
        }
        let chunk_bounds = tooltip_line_bounds(
            flow.x,
            flow.y,
            chunk_width.max(1.0),
            flow.line_height.min(segment_run.bounds.height),
        );
        tr.emit(
            chunk,
            chunk_bounds,
            TextJustify::Left,
            segment_run.font_size,
            segment.color,
            false,
        );
        flow.x += chunk_width;
    }
}

fn measure_tooltip_segments_width(
    tr: &mut TooltipTextRenderer<'_>,
    segments: &[TooltipTextSegmentRender],
    font_size: f32,
) -> f32 {
    segments
        .iter()
        .map(|segment| {
            tr.font_sys
                .measure_markup_width(&segment.text, None, font_size)
        })
        .sum()
}

fn tooltip_segment_start_x(
    bounds: Rectangle,
    justify: TextJustify,
    total_width: f32,
    wrap: bool,
) -> f32 {
    if wrap {
        return bounds.x;
    }
    match justify {
        TextJustify::Center => bounds.x + ((bounds.width - total_width) / 2.0).max(0.0),
        TextJustify::Right => bounds.x + (bounds.width - total_width).max(0.0),
        _ => bounds.x,
    }
}

fn tooltip_segment_chunks(text: &str, wrap: bool) -> Box<dyn Iterator<Item = &str> + '_> {
    if wrap {
        Box::new(text.split_inclusive(char::is_whitespace))
    } else {
        Box::new(std::iter::once(text))
    }
}

fn starts_wrapped_tooltip_segment_line(
    wrap: bool,
    chunk: &str,
    x: f32,
    chunk_width: f32,
    left: f32,
    right: f32,
) -> bool {
    wrap && x > left && x + chunk_width > right && !chunk.trim().is_empty()
}

#[derive(Clone, Copy)]
struct TooltipLinePlacement {
    x: f32,
    y: f32,
    width: f32,
    height: f32,
}

struct TooltipTextRun<'a> {
    text: &'a str,
    bounds: Rectangle,
    justify: TextJustify,
    font_size: f32,
    color: [f32; 4],
    wrap: bool,
}

fn tooltip_line_bounds(x: f32, y: f32, width: f32, height: f32) -> Rectangle {
    Rectangle::new(Point::new(x, y), Size::new(width, height))
}

fn emit_tooltip_text_run(
    batch: &mut QuadBatch,
    font_sys: &mut WowFontSystem,
    glyph_atlas: &mut GlyphAtlas,
    run: TooltipTextRun<'_>,
) {
    emit_text_quads(
        batch,
        font_sys,
        glyph_atlas,
        crate::render::glyph::StyledTextRequest {
            shape: crate::render::glyph::TextLayoutCacheRequest {
                text: run.text,
                bounds: run.bounds,
                font_path: None,
                font_size: run.font_size,
                word_wrap: run.wrap,
                max_lines: 0,
                spacing: 0.0,
                smooth_scaling: false,
            },
            style: crate::render::glyph::TextStyle {
                color: run.color,
                justify_h: run.justify,
                justify_v: TextJustify::Center,
                shadow: None,
                shadow_offset: (0.0, 0.0),
                outline: TextOutline::None,
                alpha_gradient: None,
            },
            pre_stripped: None,
        },
        GLYPH_ATLAS_TEX_INDEX,
    );
}

#[cfg(test)]
#[path = "tooltip_tests.rs"]
mod tooltip_tests;
