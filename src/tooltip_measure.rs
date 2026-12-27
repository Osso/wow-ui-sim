//! Tooltip sizing and nine-slice inset geometry shared by Lua queries and rendering.

mod wrath;

use std::sync::OnceLock;

use crate::atlas::{NineSliceAtlasInfo, get_nine_slice_atlas_info};
use crate::lua_api::SimState;
use crate::lua_api::tooltip::{
    TOOLTIP_TEXTURE_REGION_RIGHT, attachment_overflow, attachment_width_groups,
};
use crate::render::font::{LineRule, WowFontSystem, line_height};

/// Cached nine-slice atlas info for the default tooltip border.
pub fn tooltip_nine_slice() -> Option<&'static NineSliceAtlasInfo> {
    static CACHE: OnceLock<Option<NineSliceAtlasInfo>> = OnceLock::new();
    CACHE
        .get_or_init(|| get_nine_slice_atlas_info("Tooltip"))
        .as_ref()
}

pub const TOOLTIP_PADDING_H: f32 = 12.0;
pub const TOOLTIP_PADDING_V: f32 = 12.0;
pub const TOOLTIP_LINE_SPACING: f32 = 2.0;
pub const TOOLTIP_HEADER_FONT_SIZE: f32 = 14.0;
pub const TOOLTIP_BODY_FONT_SIZE: f32 = 12.0;
const DOUBLE_LINE_GAP: f32 = 20.0;
// Local UI value, clean-room wow-tooltip-units-12340-facts.md, revision0e4e9fe0.
const WRATH_DOUBLE_LINE_GAP: f32 = 38.400002;
pub const TOOLTIP_CENTER_OVERLAP: f32 = 4.0;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TooltipTextInsets {
    pub left: f32,
    pub right: f32,
    pub top: f32,
    pub bottom: f32,
}

/// The line rule of the lines of tooltip `id`: its text is drawn at the
/// effective scale of the tooltip frame.
pub fn tooltip_line_rule(state: &SimState, id: u64) -> LineRule {
    let scale = state.widgets.get(id).map_or(1.0, |f| f.effective_scale);
    LineRule::Pixel {
        px_per_unit: state.px_per_unit() * scale,
    }
}

/// Measure a tooltip's required width and height from its lines.
///
/// Two-pass approach: first determine width from non-wrapping lines,
/// then measure wrapped lines' heights against that width.
pub fn measure_tooltip(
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
    let rule = tooltip_line_rule(state, id);
    let td = match state.tooltips.get(&id) {
        Some(td) => td,
        None => return (0.0, 0.0),
    };

    let line_spacing = td.line_spacing.unwrap_or(TOOLTIP_LINE_SPACING);

    // Pass 1: determine content width from non-wrapping lines.
    let content_width = measure_tooltip_content_width(td, &state.widgets, font_system)
        .max(picture_rows_width(state, td, font_system));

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
                (Some(content_width), rule),
            )
        } else {
            let texts = (line.left_text.as_str(), line.right_text.as_deref());
            legacy_line_height(font_system, texts, font_size, rule)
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
    let (font, size, scale, spacing, rule) = native_line_font(state, td, index, false);
    let text = native_line_markup(state, td, index, false, &line.left_text);
    let measured = fonts.measure_markup_height(
        text,
        font.as_deref(),
        size,
        wrapped.then_some(wrap_width / scale),
        spacing,
        rule,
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
    let (font, size, scale, spacing, rule) = native_line_font(state, td, index, true);
    let text = native_line_markup(state, td, index, true, right_text);
    fonts.measure_markup_height(text, font.as_deref(), size, None, spacing, rule) * scale
}

fn native_line_font(
    state: &SimState,
    td: &crate::lua_api::tooltip::TooltipData,
    index: usize,
    right: bool,
) -> (Option<String>, f32, f32, f32, LineRule) {
    let ppu = state.px_per_unit();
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
                frame.spacing_before_text_scale(),
                frame.measured_line_rule(ppu),
            )
        })
        .unwrap_or_else(|| {
            let rule = LineRule::Pixel { px_per_unit: ppu };
            (None, tooltip_line_font_size(index), 1.0, 0.0, rule)
        })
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

pub fn tooltip_column_gap(left: &str, right: Option<&str>, effective_scale: f32) -> f32 {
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
pub fn measure_tooltip_content_width(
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

/// The widest row that has a picture at its left.
fn picture_rows_width(
    state: &SimState,
    td: &crate::lua_api::tooltip::TooltipData,
    fonts: &mut WowFontSystem,
) -> f32 {
    td.row_textures
        .iter()
        .filter_map(|&(row, _)| Some((row, td.lines.get(row)?)))
        .map(|(row, line)| {
            measure_tooltip_text_width(fonts, &line.left_text, tooltip_line_font_size(row))
                + wrath::attachment_width(state, td, row)
        })
        .fold(0.0, f32::max)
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

pub fn measure_tooltip_text_width(
    font_system: &mut WowFontSystem,
    text: &str,
    font_size: f32,
) -> f32 {
    font_system.measure_markup_width(text, None, font_size)
}

/// Height of an unwrapped legacy tooltip line: one line of the font, or more
/// when an inline icon on either side is taller.
pub fn legacy_line_height(
    font_system: &mut WowFontSystem,
    (left, right): (&str, Option<&str>),
    font_size: f32,
    rule: LineRule,
) -> f32 {
    let line_height = line_height(font_size, rule).unwrap_or(0.0);
    [Some(left), right]
        .into_iter()
        .flatten()
        .filter(|text| crate::render::inline_markup::has_inline_icons(text))
        .map(|text| font_system.measure_markup_height(text, None, font_size, None, 0.0, rule))
        .fold(line_height, f32::max)
}

fn measure_tooltip_text_height(
    font_system: &mut WowFontSystem,
    text: &str,
    font_size: f32,
    (wrap_width, rule): (Option<f32>, LineRule),
) -> f32 {
    font_system.measure_markup_height(text, None, font_size, wrap_width, 0.0, rule)
}

fn tooltip_visible_text(text: &str) -> String {
    crate::render::strip_wow_markup(text)
}

pub fn tooltip_line_font_size(index: usize) -> f32 {
    if index == 0 {
        TOOLTIP_HEADER_FONT_SIZE
    } else {
        TOOLTIP_BODY_FONT_SIZE
    }
}

pub fn tooltip_text_insets() -> TooltipTextInsets {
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

pub fn scaled_tooltip_text_insets(eff_scale: f32) -> TooltipTextInsets {
    let insets = tooltip_text_insets();
    TooltipTextInsets {
        left: insets.left * eff_scale,
        right: insets.right * eff_scale,
        top: insets.top * eff_scale,
        bottom: insets.bottom * eff_scale,
    }
}

fn tooltip_center_inset(piece_extent: f32) -> f32 {
    (piece_extent - TOOLTIP_CENTER_OVERLAP).max(0.0)
}
