//! Tooltip visual rendering — sizing, data collection, and quad emission.

use std::collections::HashMap;

use iced::{Point, Rectangle, Size};

use super::quad_builders::color_with_alpha;
use wow_ui_sim::lua_api::SimState;
use wow_ui_sim::lua_api::tooltip::{TooltipRow, layout_skips_hidden_rows};
use wow_ui_sim::render::QuadBatch;
use wow_ui_sim::render::font::{LineRule, WowFontSystem, line_height};
use wow_ui_sim::render::glyph::{
    GlyphAtlas, InlineTextRequest, InlineTextRun, emit_inline_markup_quads, emit_text_quads,
};
use wow_ui_sim::render::shader::GLYPH_ATLAS_TEX_INDEX;
use wow_ui_sim::widget::{TextJustify, TextOutline};

use wow_ui_sim::tooltip_measure::{
    TOOLTIP_LINE_SPACING, legacy_line_height, measure_tooltip, scaled_tooltip_text_insets,
    tooltip_column_gap, tooltip_face, tooltip_line_font_size, tooltip_line_rule,
    tooltip_nine_slice,
};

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

/// Resolve layout geometry, preserving legacy-profile tooltip measurement.
pub fn prepare_tooltip_layout(state: &mut SimState, font_system: &mut WowFontSystem) -> Vec<u64> {
    if !matches!(
        wow_ui_sim::client_profile::ACTIVE,
        wow_ui_sim::client_profile::ClientProfile::Retail
            | wow_ui_sim::client_profile::ClientProfile::Ptr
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
            let wrath = wow_ui_sim::client_profile::ACTIVE
                == wow_ui_sim::client_profile::ClientProfile::Wrath;
            let native = matches!(
                wow_ui_sim::client_profile::ACTIVE,
                wow_ui_sim::client_profile::ClientProfile::Retail
                    | wow_ui_sim::client_profile::ClientProfile::Ptr
            );
            let mut render = tooltip_line_render(
                (i, rule),
                if wrath { line.wrap } else { td.row_wraps(i) },
                alpha,
                td.row(widgets, i, false),
                td.row(widgets, i, true),
            );
            render.left_hidden = td.left_line_is_hidden(widgets, i);
            if td.right_line_is_hidden(widgets, i) {
                render.right_text = None;
            }
            if native {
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
    mut tooltip: TooltipRender<'_>,
    text_ctx: &mut Option<(&mut WowFontSystem, &mut GlyphAtlas)>,
) {
    let data = tooltip.tooltip_data.and_then(|map| map.get(&tooltip.id));
    let Some(data) = data else { return };

    if !tooltip.has_backdrop {
        emit_default_background(&mut tooltip);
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

fn emit_default_background(tooltip: &mut TooltipRender<'_>) {
    if tooltip.draw_background {
        emit_tooltip_background(tooltip.batch, tooltip.bounds, tooltip.eff_alpha);
    } else {
        emit_tooltip_center_fill(tooltip.batch, tooltip.bounds, tooltip.eff_alpha);
    }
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

    let x = bounds.x + ns.corner_tl.width;
    let y = bounds.y + ns.corner_tl.height;
    let width = bounds.width - ns.corner_tl.width - ns.corner_tr.width;
    let height = bounds.height - ns.corner_tl.height - ns.corner_bl.height;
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
            wow_ui_sim::client_profile::ACTIVE,
            wow_ui_sim::client_profile::ClientProfile::Retail
                | wow_ui_sim::client_profile::ClientProfile::Ptr
        ) {
            line.measured_height * eff_scale
        } else if line.wrap && !line.left_text.is_empty() {
            let face = tooltip_face(font_size, text_renderer.glyph_atlas.pixel_rule());
            text_renderer.font_sys.measure_text_height(
                &line.left_text,
                &face,
                Some(content_width),
                0.0,
            )
        } else {
            let px_per_unit = text_renderer.glyph_atlas.line_px_per_unit() * eff_scale;
            legacy_line_height(
                text_renderer.font_sys,
                (&line.left_text, line.right_text.as_deref()),
                &tooltip_face(line.font_size, LineRule::Pixel { px_per_unit }),
            ) * eff_scale
        };

        let left_origin = if matches!(
            wow_ui_sim::client_profile::ACTIVE,
            wow_ui_sim::client_profile::ClientProfile::Retail
                | wow_ui_sim::client_profile::ClientProfile::Ptr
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

        if !(line.left_hidden && layout_skips_hidden_rows()) {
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
    let face = tooltip_face(font_size, tr.glyph_atlas.pixel_rule());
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
    mut segment_run: TooltipTextSegments<'_>,
) {
    if tooltip_text_has_inline_icons(segment_run) {
        emit_inline_tooltip_text(tr, segment_run);
        return;
    }
    if segment_run.segments.is_empty() {
        emit_unsegmented_tooltip_text(tr, segment_run);
        return;
    }

    let atlas = &tr.glyph_atlas;
    let sides = atlas.text_sides(segment_run.bounds, TextJustify::Left, atlas.pixel_rule());
    segment_run.bounds.x = sides.x;
    let mut flow = tooltip_segment_flow(tr, segment_run);
    let mut chunks = tooltip_chunks(segment_run.segments, segment_run.wrap).peekable();
    while let Some((color, chunk)) = chunks.next() {
        let after = chunks.peek().and_then(|(_, next)| next.chars().next());
        emit_tooltip_segment_chunk(tr, segment_run, (chunk, after, color), &mut flow);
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
    let rule = tr.glyph_atlas.pixel_rule();
    emit_inline_markup_quads(
        tr.batch,
        tr.font_sys,
        tr.glyph_atlas,
        &inline_tooltip_request(&segment_run, &runs, rule),
        false,
    );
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
    rule: LineRule,
) -> InlineTextRequest<'a> {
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
        justify_h: segment_run.justify,
        justify_v: TextJustify::Left,
        word_wrap: segment_run.wrap,
        max_lines: 0,
        spacing: 0.0,
        rule,
        glyph_tex_index: GLYPH_ATLAS_TEX_INDEX,
        shadow_color: None,
        shadow_offset: (0.0, 0.0),
        outline: TextOutline::None,
        alpha: segment_run.color[3],
        indent: 0.0,
    }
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
    let rule = tr.glyph_atlas.pixel_rule();
    let line_height = line_height(segment_run.font_size, rule).unwrap_or(0.0);
    let total_width = measure_tooltip_segments_width(tr, segment_run, rule);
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

/// Draw one chunk, which the letter `after` follows.
fn emit_tooltip_segment_chunk(
    tr: &mut TooltipTextRenderer<'_>,
    segment_run: TooltipTextSegments<'_>,
    (chunk, after, color): (&str, Option<char>, [f32; 4]),
    flow: &mut TooltipSegmentFlow,
) {
    let rule = tr.glyph_atlas.pixel_rule();
    let face = tooltip_face(segment_run.font_size, rule);
    let chunk_width = tr.font_sys.measure_text_advance((chunk, after), &face);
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
        tr.glyph_atlas.text_start(flow.x, rule),
        flow.y,
        chunk_width.max(1.0),
        flow.line_height.min(segment_run.bounds.height),
    );
    tr.emit(
        chunk,
        chunk_bounds,
        TextJustify::Left,
        segment_run.font_size,
        color,
        false,
    );
    flow.x += chunk_width;
}

fn measure_tooltip_segments_width(
    tr: &mut TooltipTextRenderer<'_>,
    segment_run: TooltipTextSegments<'_>,
    rule: LineRule,
) -> f32 {
    let line: String = tooltip_chunks(segment_run.segments, false)
        .map(|(_, text)| text)
        .collect();
    let face = tooltip_face(segment_run.font_size, rule);
    tr.font_sys.measure_text_advance((&line, None), &face)
}

/// The colored chunks of `segments` in reading order.
fn tooltip_chunks(
    segments: &[TooltipTextSegmentRender],
    wrap: bool,
) -> impl Iterator<Item = ([f32; 4], &str)> {
    segments.iter().flat_map(move |segment| {
        tooltip_segment_chunks(&segment.text, wrap).map(move |chunk| (segment.color, chunk))
    })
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
    let rule = glyph_atlas.pixel_rule();
    emit_text_quads(
        batch,
        font_sys,
        glyph_atlas,
        wow_ui_sim::render::glyph::StyledTextRequest {
            shape: wow_ui_sim::render::glyph::TextLayoutCacheRequest {
                text: run.text,
                bounds: run.bounds,
                font_path: None,
                font_size: run.font_size,
                word_wrap: run.wrap,
                max_lines: 0,
                spacing: 0.0,
                rule,
                indent: 0.0,
            },
            style: tooltip_run_style(run.color, run.justify),
            pre_stripped: None,
        },
        GLYPH_ATLAS_TEX_INDEX,
    );
}

fn tooltip_run_style(
    color: [f32; 4],
    justify: TextJustify,
) -> wow_ui_sim::render::glyph::TextStyle {
    wow_ui_sim::render::glyph::TextStyle {
        color,
        justify_h: justify,
        justify_v: TextJustify::Center,
        shadow: None,
        shadow_offset: (0.0, 0.0),
        outline: TextOutline::None,
        alpha_gradient: None,
    }
}

#[cfg(test)]
#[path = "tooltip_tests.rs"]
mod tooltip_tests;
