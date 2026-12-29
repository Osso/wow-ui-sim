//! Tooltip visual rendering — sizing, data collection, and quad emission.

use std::collections::HashMap;

use iced::{Point, Rectangle, Size};

use super::quad_builders::{color_with_alpha, segment_color_changes};
use wow_ui_sim::lua_api::SimState;
use wow_ui_sim::lua_api::tooltip::{TooltipRow, rows_have_geometry};
use wow_ui_sim::render::QuadBatch;
use wow_ui_sim::render::font::{LineRule, TextFace, WowFontSystem, line_height};
use wow_ui_sim::render::glyph::{
    GlyphAtlas, InlineTextRequest, InlineTextRun, StyledTextRequest, TextLayoutCacheRequest,
    TextStyle, emit_colored_text_quads, emit_inline_markup_quads,
};
use wow_ui_sim::render::shader::GLYPH_ATLAS_TEX_INDEX;
use wow_ui_sim::widget::{TextJustify, TextOutline};

use wow_ui_sim::tooltip_measure::{
    TOOLTIP_LINE_SPACING, lay_out_tooltip, legacy_line_height, row_shadow_offset,
    scaled_tooltip_text_insets, shadowed_tooltip_face, tooltip_column_gap, tooltip_face,
    tooltip_line_font_size, tooltip_line_rule, tooltip_nine_slice,
};

/// Pre-collected tooltip render data for a single tooltip frame.
pub struct TooltipRenderData {
    pub lines: Vec<TooltipLineRender>,
    pub line_spacing: f32,
    pub left_text_offsets: Vec<Option<[f32; 2]>>,
    pub right_text_offsets: Vec<Option<f32>>,
    /// Frame width beside the rows. The other clients place their rows with the offsets.
    pub wrath_padding: f32,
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
    /// The assigned width of a wrapped left FontString, which excludes
    /// the row inset and attachment reservation (WM63 L23).
    pub left_width: Option<f32>,
    /// The shadow offsets of the left and the right text. The shadow is not
    /// drawn, but the line breaks keep its room.
    pub shadow_offsets: [(f32, f32); 2],
}

impl TooltipLineRender {
    /// The painted space between the columns, as the layout reserves it.
    fn column_gap(&self, effective_scale: f32) -> f32 {
        let left = if self.left_hidden {
            ""
        } else {
            &self.left_text
        };
        tooltip_column_gap(left, self.right_text.as_deref(), effective_scale)
    }
}

pub struct TooltipTextSegmentRender {
    pub text: String,
    pub color: [f32; 4],
}

/// Resolve layout geometry. Retail and PTR size a tooltip only at its native triggers; the other
/// clients also do it here, because `AddLine` only estimates the size.
pub fn prepare_tooltip_layout(state: &mut SimState, font_system: &mut WowFontSystem) -> Vec<u64> {
    if !matches!(
        wow_ui_sim::client_profile::ACTIVE,
        wow_ui_sim::client_profile::ClientProfile::Retail
            | wow_ui_sim::client_profile::ClientProfile::Ptr
    ) {
        lay_out_shown_tooltips(state, font_system);
    }
    let roots = state.widgets.pending_layout_roots();
    state.ensure_layout_rects();
    roots
}

fn lay_out_shown_tooltips(state: &mut SimState, font_system: &mut WowFontSystem) {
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
        lay_out_tooltip(state, id, font_system);
    }
}

/// Collect render data for all visible tooltips with lines.
pub fn collect_tooltip_data(state: &SimState) -> HashMap<u64, TooltipRenderData> {
    let mut result = HashMap::new();
    for (&id, td) in &state.tooltips {
        let Some(alpha) = tooltip_alpha(state, id, td) else {
            continue;
        };
        let rule = tooltip_line_rule(state, id);
        let lines = collect_tooltip_lines(td, &state.widgets, (alpha, rule));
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
                wrath_padding: if rows_have_geometry() {
                    0.0
                } else {
                    td.padding[0]
                },
            },
        );
    }
    result
}

fn left_text_anchor_offset(
    state: &SimState,
    tooltip_id: u64,
    td: &wow_ui_sim::lua_api::tooltip::TooltipData,
    index: usize,
) -> Option<[f32; 2]> {
    use wow_ui_sim::widget::AnchorPoint;

    let id = *td.left_line_ids.get(index)?;
    let frame = state.widgets.get(id)?;
    let (previous, relative_point) = if index == 0 {
        (tooltip_id, AnchorPoint::Top)
    } else {
        (*td.left_line_ids.get(index - 1)?, AnchorPoint::Bottom)
    };
    // Mists, Era and Anniversary: `AddTexture` puts the row beside the text of the row above.
    if let Some(beside) = frame.anchors.iter().find(|anchor| {
        index > 0
            && anchor.point == AnchorPoint::TopLeft
            && anchor.relative_point == AnchorPoint::BottomLeft
            && anchor.relative_to_id == Some(previous as usize)
    }) {
        let above = left_text_anchor_offset(state, tooltip_id, td, index - 1)?;
        return Some([above[0] + beside.x_offset, -beside.y_offset]);
    }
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
    td: &wow_ui_sim::lua_api::tooltip::TooltipData,
    index: usize,
) -> Option<f32> {
    use wow_ui_sim::widget::AnchorPoint;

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
    td: &wow_ui_sim::lua_api::tooltip::TooltipData,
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

fn tooltip_has_render_content(td: &wow_ui_sim::lua_api::tooltip::TooltipData) -> bool {
    !td.lines.is_empty() || td.allow_show_with_no_lines
}

fn collect_tooltip_lines(
    td: &wow_ui_sim::lua_api::tooltip::TooltipData,
    widgets: &wow_ui_sim::widget::WidgetRegistry,
    (alpha, rule): (f32, LineRule),
) -> Vec<TooltipLineRender> {
    td.lines
        .iter()
        .enumerate()
        .map(|(i, line)| {
            // Wrath does not use the rule of a forced minimum width.
            let wrap = if rows_have_geometry() {
                td.row_wraps(i)
            } else {
                line.wrap
            };
            let mut render = tooltip_line_render(
                (i, rule),
                wrap,
                alpha,
                td.row(widgets, i, false),
                td.row(widgets, i, true),
            );
            render.shadow_offsets =
                [false, true].map(|right| row_shadow_offset(td, widgets, i, right));
            render.left_hidden = td.left_line_is_hidden(widgets, i);
            if td.right_line_is_hidden(widgets, i) {
                render.right_text = None;
            }
            if rows_have_geometry() {
                apply_native_row_geometry(td, widgets, i, &mut render);
            }
            render
        })
        .collect()
}

fn apply_native_row_geometry(
    td: &wow_ui_sim::lua_api::tooltip::TooltipData,
    widgets: &wow_ui_sim::widget::WidgetRegistry,
    index: usize,
    render: &mut TooltipLineRender,
) {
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
    (index, rule): (usize, LineRule),
    wrap: bool,
    alpha: f32,
    left: TooltipRow<'_>,
    right: TooltipRow<'_>,
) -> TooltipLineRender {
    TooltipLineRender {
        left_text: left.text.unwrap_or_default().to_owned(),
        left_hidden: false,
        left_color: color_with_alpha(&left.color, alpha),
        left_segments: tooltip_text_segment_renders(&left, alpha),
        right_text: right.text.map(str::to_owned),
        right_color: color_with_alpha(&right.color, alpha),
        right_segments: tooltip_text_segment_renders(&right, alpha),
        font_size: tooltip_line_font_size(index),
        wrap,
        measured_height: line_height(tooltip_line_font_size(index), rule).unwrap_or(0.0),
        left_width: None,
        shadow_offsets: [(0.0, 0.0); 2],
    }
}

/// The alpha of the row color applies also to the letters in an escape.
fn tooltip_text_segment_renders(row: &TooltipRow<'_>, alpha: f32) -> Vec<TooltipTextSegmentRender> {
    row.segments
        .iter()
        .map(|segment| TooltipTextSegmentRender {
            text: segment.text.clone(),
            color: {
                let color = segment.color.as_ref().unwrap_or(&row.color);
                [color.r, color.g, color.b, row.color.a * alpha]
            },
        })
        .collect()
}

/// Emit quads for a GameTooltip frame: background, border, and text lines.
pub fn build_tooltip_quads(
    tooltip: TooltipRender<'_>,
    text_ctx: &mut Option<(&mut WowFontSystem, &mut GlyphAtlas)>,
) {
    let data = tooltip.tooltip_data.and_then(|map| map.get(&tooltip.id));
    let Some(data) = data else { return };

    if tooltip.draw_background && !tooltip.has_backdrop {
        emit_tooltip_background(tooltip.batch, tooltip.bounds, tooltip.eff_alpha);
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

/// Render tooltip text lines with wrapping-aware height measurement.
fn emit_tooltip_lines(
    text_renderer: &mut TooltipTextRenderer<'_>,
    data: &TooltipRenderData,
    bounds: Rectangle,
    eff_scale: f32,
) {
    let insets = scaled_tooltip_text_insets(eff_scale);
    let content_x = bounds.x + insets.left;
    let content_width = bounds.width - insets.left - insets.right - data.wrath_padding * eff_scale;
    let mut y = bounds.y + insets.top;
    let mut left_bottom = Some(bounds.y);

    for (index, line) in data.lines.iter().enumerate() {
        let font_size = scaled_tooltip_font_size(line.font_size, eff_scale);
        let line_height = if rows_have_geometry() {
            line.measured_height * eff_scale
        } else if line.wrap && !line.left_text.is_empty() {
            let face = atlas_face(text_renderer.glyph_atlas, font_size, line.shadow_offsets[0]);
            text_renderer.font_sys.measure_text_height(
                &line.left_text,
                &face,
                Some(content_width),
                0.0,
            )
        } else {
            let atlas = &text_renderer.glyph_atlas;
            let px_per_unit = atlas.line_px_per_unit() * eff_scale;
            let rule = LineRule::Pixel { px_per_unit };
            let face = tooltip_face(line.font_size, rule, atlas.window_shape());
            legacy_line_height(
                text_renderer.font_sys,
                (&line.left_text, line.right_text.as_deref()),
                &face,
            ) * eff_scale
        };

        let left_origin = if rows_have_geometry() {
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

        if !(line.left_hidden && rows_have_geometry()) {
            y += line_height + data.line_spacing * eff_scale;
        }
    }
}

fn scaled_tooltip_font_size(font_size: f32, eff_scale: f32) -> f32 {
    font_size * eff_scale
}

pub struct TooltipRender<'a> {
    pub batch: &'a mut QuadBatch,
    pub bounds: Rectangle,
    pub tooltip_data: Option<&'a HashMap<u64, TooltipRenderData>>,
    pub id: u64,
    pub eff_alpha: f32,
    pub eff_scale: f32,
    pub draw_background: bool,
    /// The native backdrop is the background; the tooltip adds none.
    pub has_backdrop: bool,
}

struct TooltipTextRenderer<'a> {
    batch: &'a mut QuadBatch,
    font_sys: &'a mut WowFontSystem,
    glyph_atlas: &'a mut GlyphAtlas,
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
    let face = atlas_face(tr.glyph_atlas, font_size, line.shadow_offsets[1]);
    let right_width = line
        .right_text
        .as_ref()
        .map(|t| tr.font_sys.measure_markup_width(t, &face));

    let gap = line.column_gap(eff_scale);
    let left_width = match (line.left_width, right_width) {
        (Some(assigned), _) => assigned * eff_scale,
        // A wrapped row has its right text (of a forced minimum width) over the full width.
        _ if line.wrap => placement.width,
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
            let right_start = if line.wrap { 0.0 } else { left_width };
            emit_right_tooltip_text(tr, line, placement, right_start, right_text, font_size);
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
            shadow_offset: line.shadow_offsets[0],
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
    let gap = line.column_gap(effective_scale);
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
            shadow_offset: line.shadow_offsets[1],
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
    shadow_offset: (f32, f32),
    /// Screen pixels per UI unit, for inline icon sizes.
    icon_scale: f32,
}

/// Draw a text of a line. Its color segments are colors in one text, so the lines break where the
/// measured text breaks.
fn emit_tooltip_text_segments(
    tr: &mut TooltipTextRenderer<'_>,
    segment_run: TooltipTextSegments<'_>,
) {
    if tooltip_text_has_inline_icons(segment_run) {
        emit_inline_tooltip_text(tr, segment_run);
        return;
    }
    let segments = segment_run.segments.iter();
    let segments = segments.map(|segment| (segment.text.as_str(), segment.color));
    let colors = segment_color_changes(segments, segment_run.color);
    let rule = tr.glyph_atlas.pixel_rule();
    emit_colored_text_quads(
        tr.batch,
        tr.font_sys,
        tr.glyph_atlas,
        StyledTextRequest {
            shape: tooltip_text_shape(&segment_run, rule),
            style: tooltip_run_style(&segment_run),
            pre_stripped: None,
        },
        GLYPH_ATLAS_TEX_INDEX,
        &colors,
    );
}

fn tooltip_text_shape<'a>(
    run: &TooltipTextSegments<'a>,
    rule: LineRule,
) -> TextLayoutCacheRequest<'a> {
    TextLayoutCacheRequest {
        text: run.text,
        bounds: run.bounds,
        font_path: None,
        font_size: run.font_size,
        word_wrap: run.wrap,
        max_lines: 0,
        spacing: 0.0,
        rule,
        indent: 0.0,
    }
}

fn tooltip_text_has_inline_icons(segment_run: TooltipTextSegments<'_>) -> bool {
    use wow_ui_sim::render::inline_markup::has_inline_icons;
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
    let runs = inline_tooltip_runs(&segment_run);
    let request = inline_tooltip_request(&segment_run, &runs, tr.glyph_atlas);
    emit_inline_markup_quads(tr.batch, tr.font_sys, tr.glyph_atlas, &request, false);
}

/// The colored runs of a line: its segments, or its one text.
fn inline_tooltip_runs<'a>(segment_run: &TooltipTextSegments<'a>) -> Vec<InlineTextRun<'a>> {
    if segment_run.segments.is_empty() {
        return vec![InlineTextRun {
            text: segment_run.text,
            color: segment_run.color,
        }];
    }
    segment_run
        .segments
        .iter()
        .map(|segment| InlineTextRun {
            text: &segment.text,
            color: segment.color,
        })
        .collect()
}

fn inline_tooltip_request<'a>(
    segment_run: &TooltipTextSegments<'_>,
    runs: &'a [InlineTextRun<'a>],
    atlas: &GlyphAtlas,
) -> InlineTextRequest<'a> {
    let rule = atlas.pixel_rule();
    let line_height = line_height(segment_run.font_size, rule).unwrap_or(0.0);
    let size = Size::new(
        segment_run.bounds.width,
        line_height.max(segment_run.bounds.height),
    );
    InlineTextRequest {
        runs,
        bounds: Rectangle::new(segment_run.bounds.position(), size),
        font_path: None,
        font_size: segment_run.font_size,
        icon_scale: segment_run.icon_scale,
        window: atlas.window_shape(),
        justify_h: segment_run.justify,
        justify_v: TextJustify::Left,
        word_wrap: segment_run.wrap,
        max_lines: 0,
        spacing: 0.0,
        rule,
        glyph_tex_index: GLYPH_ATLAS_TEX_INDEX,
        shadow_color: None,
        shadow_offset: segment_run.shadow_offset,
        outline: TextOutline::None,
        alpha: segment_run.color[3],
        indent: 0.0,
    }
}

#[derive(Clone, Copy)]
struct TooltipLinePlacement {
    x: f32,
    y: f32,
    width: f32,
    height: f32,
}

/// The face of a tooltip text with a shadow at `shadow_offset`, as `atlas` draws it.
fn atlas_face(atlas: &GlyphAtlas, size: f32, shadow_offset: (f32, f32)) -> TextFace<'static> {
    shadowed_tooltip_face(
        size,
        atlas.pixel_rule(),
        atlas.window_shape(),
        shadow_offset,
    )
}

fn tooltip_line_bounds(x: f32, y: f32, width: f32, height: f32) -> Rectangle {
    Rectangle::new(Point::new(x, y), Size::new(width, height))
}

fn tooltip_run_style(run: &TooltipTextSegments<'_>) -> TextStyle {
    TextStyle {
        color: run.color,
        justify_h: run.justify,
        justify_v: TextJustify::Center,
        shadow: None,
        shadow_offset: run.shadow_offset,
        outline: TextOutline::None,
        alpha_gradient: None,
    }
}

#[cfg(test)]
#[path = "tooltip_tests.rs"]
mod tooltip_tests;
