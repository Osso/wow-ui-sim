//! Lightweight tooltip sizing for Lua-visible geometry.
//!
//! The renderer performs the final glyph-backed measurement, but Lua queries
//! such as `GameTooltip:GetWidth()` can run before the next draw. Keep the
//! frame's stored size plausible as soon as tooltip content changes.

use crate::lua_api::tooltip::{
    TooltipData, TooltipLine, TooltipRowReservation, TooltipTexture, attachment_overflow,
    attachment_width_groups,
};
use crate::render::font::{LineRule, line_height};
use crate::tooltip_measure::tooltip_line_rule;

const TOOLTIP_PADDING_H: f32 = 12.0;
const TOOLTIP_PADDING_V: f32 = 12.0;
const TOOLTIP_LINE_SPACING: f32 = 2.0;
const TOOLTIP_HEADER_FONT_SIZE: f32 = 14.0;
const TOOLTIP_BODY_FONT_SIZE: f32 = 12.0;
const APPROX_GLYPH_WIDTH: f32 = 0.55;
pub(super) const TEXTURE_LINE_SIZE: f32 = 28.0;

pub(crate) fn refresh_tooltip_geometry(sim: &mut crate::lua_api::state::SimState, tooltip_id: u64) {
    if crate::client_profile::ACTIVE == crate::client_profile::ClientProfile::Wrath {
        sim.widgets.mark_rect_dirty(tooltip_id);
        return;
    }
    let Some((width, height)) = estimated_tooltip_size(sim, tooltip_id) else {
        sim.widgets.mark_rect_dirty(tooltip_id);
        return;
    };
    let rule = tooltip_line_rule(sim, tooltip_id);
    if let Some(td) = sim.tooltips.get_mut(&tooltip_id) {
        td.row_reservations = estimated_row_reservations(td, rule);
    }

    if let Some(frame) = sim.widgets.get_mut_visual(tooltip_id) {
        frame.width = width;
        frame.height = height;
    }
    // Tooltip content refreshes can happen after the frame already has a cached
    // layout rect from a previous owner/anchor. The measured size may be the
    // same, but the cached rect can still be stale until the next resize/dump.
    sim.widgets.mark_rect_dirty(tooltip_id);
}

pub(crate) fn size_tooltip_on_native_trigger(
    lua: &rilua::vm::state::LuaState,
    sim: &mut crate::lua_api::state::SimState,
    tooltip_id: u64,
) {
    #[cfg(not(feature = "gui"))]
    let _ = lua;
    let native = matches!(
        crate::client_profile::ACTIVE,
        crate::client_profile::ClientProfile::Retail | crate::client_profile::ClientProfile::Ptr
    );
    if native
        && !sim
            .tooltips
            .get(&tooltip_id)
            .is_some_and(|td| td.owner_id.is_some())
    {
        return;
    }
    #[cfg(feature = "gui")]
    if native {
        measure_native_tooltip_geometry(lua, sim, tooltip_id);
        return;
    }
    refresh_tooltip_geometry(sim, tooltip_id);
    if native && let Some(width) = sim.widgets.get(tooltip_id).map(|frame| frame.width) {
        anchor_tooltip_lines(sim, tooltip_id, width);
    }
}

#[cfg(feature = "gui")]
fn measure_native_tooltip_geometry(
    lua: &rilua::vm::state::LuaState,
    sim: &mut crate::lua_api::state::SimState,
    tooltip_id: u64,
) {
    use crate::tooltip_measure::measure_tooltip;
    let (width, height) = match lua
        .app_data::<crate::lua_api::env::WowLuaAppData>()
        .and_then(|app| app.font_system.as_ref())
    {
        Some(fonts) => measure_tooltip(sim, tooltip_id, &mut fonts.borrow_mut()),
        None => measure_tooltip(
            sim,
            tooltip_id,
            &mut crate::render::font::WowFontSystem::new(),
        ),
    };
    if let Some(frame) = sim.widgets.get_mut_visual(tooltip_id) {
        frame.width = width;
        frame.height = height;
    }
    sim.widgets.mark_rect_dirty(tooltip_id);
    anchor_tooltip_lines(sim, tooltip_id, width);
}

/// 12340 `ShowThis` calls `CalculateSize` synchronously before showing a
/// tooltip that has an owner and at least one row
/// (handoff/laptop-labels-answers-20261018/tooltip-addtexture-12340.md).
#[cfg(feature = "gui")]
pub(crate) fn size_wrath_tooltip_on_show(
    sim: &mut crate::lua_api::state::SimState,
    tooltip_id: u64,
) {
    let mut font = crate::render::font::WowFontSystem::new();
    let (width, height) = crate::tooltip_measure::measure_tooltip(sim, tooltip_id, &mut font);
    if let Some(frame) = sim.widgets.get_mut_visual(tooltip_id) {
        frame.width = width;
        frame.height = height;
    }
    sim.widgets.mark_rect_dirty(tooltip_id);
}

/// Builds without glyph measurement keep the estimator and the deferred layout pass.
#[cfg(not(feature = "gui"))]
pub(crate) fn size_wrath_tooltip_on_show(
    sim: &mut crate::lua_api::state::SimState,
    tooltip_id: u64,
) {
    refresh_tooltip_geometry(sim, tooltip_id);
}

type TooltipAnchorRow = (Option<u64>, Option<u64>, bool, f32, TooltipRowReservation);
type TooltipSimState = crate::lua_api::state::SimState;

struct TooltipAnchorLayout {
    tooltip_id: u64,
    left: f32,
    top: f32,
    content_width: f32,
    spacing: f32,
}

fn anchor_tooltip_lines(sim: &mut TooltipSimState, tooltip_id: u64, width: f32) {
    let Some(td) = sim.tooltips.get(&tooltip_id) else {
        return;
    };
    let layout = TooltipAnchorLayout {
        tooltip_id,
        left: td.padding[2],
        top: td.padding[3],
        content_width: width - td.native_outer_padding().0,
        spacing: td.line_spacing.unwrap_or(TOOLTIP_LINE_SPACING),
    };
    let rows = tooltip_anchor_rows(td);
    let anchored = anchor_tooltip_rows(sim, &layout, &rows, td.anchored_left_lines);
    if let Some(td) = sim.tooltips.get_mut(&tooltip_id) {
        td.anchored_left_lines = anchored;
    }
}

fn tooltip_anchor_rows(td: &TooltipData) -> Vec<TooltipAnchorRow> {
    td.lines
        .iter()
        .enumerate()
        .map(|(index, line)| {
            (
                td.left_line_ids.get(index).copied(),
                td.right_line_ids.get(index).copied(),
                line.right_text
                    .as_ref()
                    .is_some_and(|text| !text.is_empty()),
                line.inset,
                td.row_reservation(index),
            )
        })
        .collect()
}

fn anchor_tooltip_rows(
    sim: &mut TooltipSimState,
    layout: &TooltipAnchorLayout,
    rows: &[TooltipAnchorRow],
    mut anchored: usize,
) -> usize {
    for (index, row) in rows.iter().enumerate() {
        let Some(line_id) = row.0.filter(|&id| id != 0) else {
            break;
        };
        let previous = if index == 0 {
            layout.tooltip_id
        } else if let Some(id) = rows[index - 1].0 {
            id
        } else {
            break;
        };
        if index >= anchored
            && anchor_left_tooltip_line(sim, layout, rows, index, line_id, previous)
        {
            anchored = index + 1;
        }
        if row.2 {
            anchor_right_tooltip_line(sim, layout, line_id, row);
        }
    }
    anchored
}

fn anchor_left_tooltip_line(
    sim: &mut TooltipSimState,
    layout: &TooltipAnchorLayout,
    rows: &[TooltipAnchorRow],
    index: usize,
    line_id: u64,
    previous: u64,
) -> bool {
    let reservation = &rows[index].4;
    // WM72/WM84: this row's top overflow and the preceding indexed row's bottom overflow separate the rows.
    let top_offset = if index == 0 {
        -10.0 - layout.top - reservation.top
    } else {
        -layout.spacing - reservation.top - rows[index - 1].4.bottom
    };
    let relative_point = if index == 0 {
        crate::widget::AnchorPoint::Top
    } else {
        crate::widget::AnchorPoint::Bottom
    };
    set_tooltip_left_anchors(
        sim,
        layout,
        line_id,
        previous,
        relative_point,
        top_offset,
        &rows[index],
    )
}

fn set_tooltip_left_anchors(
    sim: &mut TooltipSimState,
    layout: &TooltipAnchorLayout,
    line_id: u64,
    previous: u64,
    relative_point: crate::widget::AnchorPoint,
    top_offset: f32,
    row: &TooltipAnchorRow,
) -> bool {
    let Some(frame) = sim.widgets.get_mut_visual(line_id) else {
        return false;
    };
    frame.anchors = build_tooltip_left_anchors(layout, previous, relative_point, top_offset, row);
    sim.widgets.mark_rect_dirty(line_id);
    true
}

fn build_tooltip_left_anchors(
    layout: &TooltipAnchorLayout,
    previous: u64,
    relative_point: crate::widget::AnchorPoint,
    top_offset: f32,
    row: &TooltipAnchorRow,
) -> Vec<crate::widget::Anchor> {
    vec![
        tooltip_line_anchor(
            crate::widget::AnchorPoint::Top,
            previous,
            relative_point,
            0.0,
            top_offset,
        ),
        tooltip_line_anchor(
            crate::widget::AnchorPoint::Left,
            layout.tooltip_id,
            crate::widget::AnchorPoint::Left,
            10.0 + layout.left + row.3 + row.4.outward_left,
            0.0,
        ),
    ]
}

fn anchor_right_tooltip_line(
    sim: &mut TooltipSimState,
    layout: &TooltipAnchorLayout,
    line_id: u64,
    row: &TooltipAnchorRow,
) {
    let Some(right_id) = row.1.filter(|&id| id != 0) else {
        return;
    };
    let Some(frame) = sim
        .widgets
        .get_mut_visual(right_id)
        .filter(|frame| frame.visible)
    else {
        return;
    };
    frame.anchors = vec![tooltip_line_anchor(
        crate::widget::AnchorPoint::Right,
        line_id,
        crate::widget::AnchorPoint::Left,
        layout.content_width - row.3 - row.4.outward_left - row.4.outward_right,
        0.0,
    )];
    sim.widgets.mark_rect_dirty(right_id);
}

fn tooltip_line_anchor(
    point: crate::widget::AnchorPoint,
    relative_id: u64,
    relative_point: crate::widget::AnchorPoint,
    x_offset: f32,
    y_offset: f32,
) -> crate::widget::Anchor {
    crate::widget::Anchor {
        point,
        relative_to_id: Some(relative_id as usize),
        relative_point,
        x_offset,
        y_offset,
    }
}

fn estimated_tooltip_size(
    sim: &crate::lua_api::state::SimState,
    tooltip_id: u64,
) -> Option<(f32, f32)> {
    let td = sim.tooltips.get(&tooltip_id)?;
    if td.lines.is_empty() {
        return None;
    }

    let native = matches!(
        crate::client_profile::ACTIVE,
        crate::client_profile::ClientProfile::Retail | crate::client_profile::ClientProfile::Ptr
    );
    let rule = tooltip_line_rule(sim, tooltip_id);
    let reservations = estimated_row_reservations(td, rule);
    let width = if native {
        estimated_native_content_width(td, &reservations, &sim.widgets)
    } else {
        let mut width = td.min_width.max(wrapped_min_width(td));
        for (index, line) in td.lines.iter().enumerate() {
            let font_size = tooltip_line_font_size(index);
            width = width.max(
                estimated_line_width(td, line, font_size, &sim.widgets, index)
                    + line.inset
                    + reservations[index].width(),
            );
        }
        width
    };
    let mut height = 0.0;
    let line_spacing = td.line_spacing.unwrap_or(TOOLTIP_LINE_SPACING);
    for (index, line) in td.lines.iter().enumerate() {
        let font_size = tooltip_line_font_size(index);
        let reservation = reservations[index];
        if native && td.left_line_is_hidden(&sim.widgets, index) {
            continue;
        }
        if (native && height > 0.0) || (!native && index > 0) {
            height += line_spacing;
        }
        height +=
            estimated_line_height(line, font_size, rule) + reservation.top + reservation.bottom;
    }

    let (horizontal_padding, vertical_padding) = if native {
        td.native_outer_padding()
    } else {
        (TOOLTIP_PADDING_H * 2.0, TOOLTIP_PADDING_V * 2.0)
    };
    Some((width + horizontal_padding, height + vertical_padding))
}

/// WM63 L23 section 2 with estimated text widths instead of glyph measurement:
/// the same intrinsic cap, floors and shrink floors. A wrapped row cannot be
/// fitted below its assigned width without metrics, so its fitted width is its
/// intrinsic width limited to the assignment.
fn estimated_native_content_width(
    td: &TooltipData,
    reservations: &[TooltipRowReservation],
    widgets: &crate::widget::WidgetRegistry,
) -> f32 {
    let rows: Vec<crate::lua_api::tooltip::TooltipWidthRow> = td
        .lines
        .iter()
        .enumerate()
        .map(|(index, line)| {
            let font_size = tooltip_line_font_size(index);
            let left = if td.left_line_is_hidden(widgets, index) {
                0.0
            } else {
                estimated_line_side_width(line, font_size, false)
            };
            let right = if td.right_line_is_hidden(widgets, index) {
                0.0
            } else {
                estimated_line_side_width(line, font_size, true)
            };
            crate::lua_api::tooltip::TooltipWidthRow {
                reserved: line.inset + reservations[index].width(),
                left,
                right,
                hidden: td.left_line_is_hidden(widgets, index),
            }
        })
        .collect();
    td.select_content_width(&rows, |index, assigned| rows[index].left.min(assigned))
}

/// Estimated intrinsic width of one row side, including the texture row
/// profiles without native attachments append.
fn estimated_line_side_width(line: &TooltipLine, font_size: f32, right: bool) -> f32 {
    let width = if right {
        line.right_text
            .as_deref()
            .map(|text| estimated_text_width(text, font_size))
            .unwrap_or(0.0)
    } else {
        estimated_text_width(&line.left_text, font_size)
    };
    if !right && has_texture_row(line) {
        width.max(TEXTURE_LINE_SIZE)
    } else {
        width
    }
}

fn wrapped_min_width(td: &TooltipData) -> f32 {
    if td.lines.iter().any(|line| line.wrap) {
        td.custom_word_wrap_min_width
            .or(td.data_word_wrap_min_width)
            .unwrap_or(0.0)
    } else {
        0.0
    }
}

fn estimated_line_width(
    td: &TooltipData,
    line: &TooltipLine,
    font_size: f32,
    widgets: &crate::widget::WidgetRegistry,
    index: usize,
) -> f32 {
    let native = matches!(
        crate::client_profile::ACTIVE,
        crate::client_profile::ClientProfile::Retail | crate::client_profile::ClientProfile::Ptr
    );
    let (left, right) = estimated_visible_widths(td, line, font_size, widgets, index, native);
    let gap = if right == 0.0 || (native && left == 0.0) {
        0.0
    } else {
        td.double_column_reservation(line)
    };
    let text_width = left + right + gap;
    let text_width = match td.data_word_wrap_min_width.filter(|_| line.wrap) {
        Some(width) => text_width.min(td.custom_word_wrap_min_width.unwrap_or(width)),
        None => text_width,
    };
    if has_texture_row(line) {
        text_width.max(TEXTURE_LINE_SIZE)
    } else {
        text_width
    }
}

fn estimated_visible_widths(
    td: &TooltipData,
    line: &TooltipLine,
    font_size: f32,
    widgets: &crate::widget::WidgetRegistry,
    index: usize,
    native: bool,
) -> (f32, f32) {
    let left = if native && td.left_line_is_hidden(widgets, index) {
        0.0
    } else {
        estimated_text_width(&line.left_text, font_size)
    };
    let right = if native && td.right_line_is_hidden(widgets, index) {
        0.0
    } else {
        line.right_text
            .as_deref()
            .map_or(0.0, |text| estimated_text_width(text, font_size))
    };
    (left, right)
}

fn estimated_text_width(text: &str, font_size: f32) -> f32 {
    crate::render::strip_wow_markup(text).chars().count() as f32 * font_size * APPROX_GLYPH_WIDTH
}

fn estimated_line_height(line: &TooltipLine, font_size: f32, rule: LineRule) -> f32 {
    if has_texture_row(line) {
        TEXTURE_LINE_SIZE
    } else {
        line_height(font_size, rule).unwrap_or(0.0)
    }
}

/// Profiles without native attachments append a separate texture row.
fn has_texture_row(line: &TooltipLine) -> bool {
    matches!(
        line.texture,
        Some(TooltipTexture::FileDataId(_) | TooltipTexture::Path(_) | TooltipTexture::Atlas(_))
    )
}

/// WM84 reservations from estimated text heights, for builds without glyph
/// measurement. The GUI layout replaces them with measured values.
fn estimated_row_reservations(td: &TooltipData, rule: LineRule) -> Vec<TooltipRowReservation> {
    td.lines
        .iter()
        .enumerate()
        .map(|(index, line)| {
            let text_height = line_height(tooltip_line_font_size(index), rule).unwrap_or(0.0);
            let right_height = if line
                .right_text
                .as_deref()
                .is_some_and(|text| !text.is_empty())
            {
                text_height
            } else {
                0.0
            };
            let mut reservation = attachment_width_groups(line.attachments());
            (reservation.top, reservation.bottom) =
                attachment_overflow(line.attachments(), text_height, right_height);
            reservation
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

#[cfg(test)]
mod tests {
    use super::refresh_tooltip_geometry;
    use crate::lua_api::state::SimState;
    use crate::lua_api::tooltip::{TooltipData, TooltipLine};
    use crate::widget::{Frame, WidgetType};

    fn tooltip_line(text: &str) -> TooltipLine {
        TooltipLine {
            left_text: text.to_string(),
            left_color: (1.0, 1.0, 1.0),
            left_segments: Vec::new(),
            right_text: None,
            right_color: (1.0, 1.0, 1.0),
            right_segments: Vec::new(),
            wrap: false,
            texture: None,
            inset: 0.0,
        }
    }

    #[test]
    fn refresh_tooltip_geometry_marks_rect_dirty_when_size_is_unchanged() {
        let mut sim = SimState::default();
        let tooltip_id = 42;
        let mut frame = Frame {
            id: tooltip_id,
            widget_type: WidgetType::GameTooltip,
            visible: true,
            ..Default::default()
        };
        frame.anchors.push(crate::widget::Anchor {
            point: crate::widget::AnchorPoint::Left,
            relative_to_id: None,
            relative_point: crate::widget::AnchorPoint::Left,
            x_offset: 0.0,
            y_offset: 0.0,
        });
        sim.widgets.register(frame);
        sim.tooltips.insert(
            tooltip_id,
            TooltipData {
                lines: vec![tooltip_line("Stable tooltip")],
                ..Default::default()
            },
        );

        refresh_tooltip_geometry(&mut sim, tooltip_id);
        sim.widgets.clear_rect_dirty(tooltip_id);
        let (width, height) = sim
            .widgets
            .get(tooltip_id)
            .map(|frame| (frame.width, frame.height))
            .expect("tooltip frame should exist");
        if let Some(frame) = sim.widgets.get_mut(tooltip_id) {
            frame.layout_rect = Some(crate::LayoutRect {
                x: 100.0,
                y: 100.0,
                width: width + 500.0,
                height,
            });
        }

        refresh_tooltip_geometry(&mut sim, tooltip_id);

        assert!(
            sim.widgets.is_rect_dirty_self(tooltip_id),
            "tooltip content refresh should invalidate stale layout even when measured size is unchanged"
        );
    }

    #[cfg(any(feature = "client-retail", feature = "client-ptr"))]
    fn estimated_width_for_wrapped(text: &str, custom: Option<f32>) -> f32 {
        let mut sim = SimState::default();
        let tooltip_id = 11;
        sim.widgets.register(Frame {
            id: tooltip_id,
            widget_type: WidgetType::GameTooltip,
            visible: true,
            ..Default::default()
        });
        sim.tooltips.insert(
            tooltip_id,
            TooltipData {
                lines: vec![TooltipLine {
                    wrap: true,
                    ..tooltip_line(text)
                }],
                custom_word_wrap_min_width: custom,
                ..Default::default()
            },
        );
        refresh_tooltip_geometry(&mut sim, tooltip_id);
        sim.widgets
            .get(tooltip_id)
            .map(|frame| frame.width)
            .expect("tooltip frame should exist")
    }

    /// WM63 L23 section 2 for geometry estimated without glyph measurement: the
    /// intrinsic width of a wrapped row is capped at 230.4, or at the custom
    /// wrap value, and a custom value never raises the width.
    #[cfg(any(feature = "client-retail", feature = "client-ptr"))]
    #[test]
    fn estimated_wrapped_width_caps_at_the_intrinsic_cap() {
        const OUTER_PADDING: f32 = 20.48;
        let long = "word ".repeat(40);

        let default_capped = estimated_width_for_wrapped(&long, None);
        assert!(
            (default_capped - (230.4 + OUTER_PADDING)).abs() < 0.01,
            "default wrapped cap: {default_capped}"
        );

        let custom_capped = estimated_width_for_wrapped(&long, Some(200.0));
        assert!(
            (custom_capped - (200.0 + OUTER_PADDING)).abs() < 0.01,
            "custom wrapped cap: {custom_capped}"
        );

        let short = "Short";
        let short_expected =
            super::estimated_text_width(short, super::TOOLTIP_HEADER_FONT_SIZE) + OUTER_PADDING;
        let short_width = estimated_width_for_wrapped(short, Some(200.0));
        assert!(
            (short_width - short_expected).abs() < 0.01,
            "a custom wrap value is a cap, not a floor: {short_width} vs {short_expected}"
        );
    }
}
