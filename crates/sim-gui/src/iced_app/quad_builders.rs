//! Widget-specific quad emitters for rendering WoW frames.

use iced::{Point, Rectangle, Size};

use wow_ui_sim::render::font::{LineRule, TextFace, WowFontSystem, line_height, line_metrics};
use wow_ui_sim::render::glyph::{
    GlyphAtlas, InlineTextRequest, InlineTextRun, SpanRect, StyledTextRequest,
    TextLayoutCacheRequest, TextStyle, emit_inline_markup_quads, emit_styled_text_quads,
    emit_text_quads, inline_text_span_rects, styled_text_span_rects,
};
use wow_ui_sim::render::indented_wrap::indent_in_units;
use wow_ui_sim::render::shader::GLYPH_ATLAS_TEX_INDEX;
use wow_ui_sim::render::single_line::{
    Cut, DrawnLine, Line, bounding_height, constrained_width, laid_out_lines, non_space_wraps,
    permitted_lines,
};
use wow_ui_sim::render::{BlendMode, QuadBatch};
use wow_ui_sim::widget::{Affine2, MASK_TEXTURE_LIMIT, TextJustify, WidgetType};

use super::masking::{
    apply_mask_texture, apply_mask_to_deformed_texture, hide_region_quads, mask_transform,
};
use super::message_frame_render::{MessageFrameTextRenderer, emit_message_frame_text};
use super::tooltip::TooltipRenderData;
#[path = "quad_builders_backdrop.rs"]
mod backdrop;

#[path = "quad_builders_clipping.rs"]
mod clipping;

#[path = "quad_builders_animation.rs"]
mod animation;

#[path = "quad_builders_sampling.rs"]
mod sampling;

#[path = "quad_builders_textures.rs"]
mod textures;
pub(super) use textures::{slice_source_size, texture_is_deformed, texture_render_alpha};

#[path = "quad_builders_cooldown.rs"]
mod cooldown;

#[path = "quad_builders_button.rs"]
mod button;

pub(super) use animation::{
    animate_region_quads, region_transform, transform_vertices, transformed_bounds,
};
pub(super) use button::emit_button_highlight;
pub(super) use clipping::{
    clip_deformed_texture, clip_deformed_texture_to_cells, clip_recent_quads,
};
pub(super) use textures::{build_minimap_quads, build_texture_quads};

/// Build quads for a Frame widget.
pub fn build_frame_quads(
    batch: &mut QuadBatch,
    bounds: Rectangle,
    f: &wow_ui_sim::widget::Frame,
    alpha: f32,
) {
    emit_fog_of_war_quads(batch, bounds, f, alpha);

    // Nine-slice frames render their pieces through the child Texture pass
    // (see `quad_builders_textures.rs` → `emit_nine_slice_atlas`), so the
    // parent Frame must not add an extra border here. The previous 2 px gold
    // fallback used to paint a visible box behind any frame that had a
    // nine-slice layout registered — it's the "offset border box behind the
    // tooltip" artifact reported in PLAN.md #53.
}

const FOG_OPACITY: f32 = 0.6;
const FOG_EDGE_FRACTION: f32 = 0.05;
const FOG_EDGE_MIN_WIDTH: f32 = 16.0;
const FOG_EDGE_MAX_WIDTH: f32 = 48.0;

struct FogOverlayRects {
    fade: Option<Rectangle>,
    solid: Option<Rectangle>,
}

fn emit_fog_of_war_quads(
    batch: &mut QuadBatch,
    bounds: Rectangle,
    frame: &wow_ui_sim::widget::Frame,
    alpha: f32,
) {
    if !is_fog_of_war_frame(frame) {
        return;
    }
    let Some(fog_alpha) = fog_overlay_alpha(frame, alpha) else {
        return;
    };
    let Some(rects) = fog_overlay_rects(bounds) else {
        return;
    };

    if let Some(fade_bounds) = rects.fade {
        batch.push_gradient(
            fade_bounds,
            [
                [0.0, 0.0, 0.0, 0.0],
                [0.0, 0.0, 0.0, fog_alpha],
                [0.0, 0.0, 0.0, fog_alpha],
                [0.0, 0.0, 0.0, 0.0],
            ],
        );
    }
    if let Some(solid_bounds) = rects.solid {
        batch.push_solid(solid_bounds, [0.0, 0.0, 0.0, fog_alpha]);
    }
}

fn is_fog_of_war_frame(frame: &wow_ui_sim::widget::Frame) -> bool {
    frame
        .object_type_name
        .as_deref()
        .is_some_and(|name| name.eq_ignore_ascii_case("FogOfWarFrame"))
        && frame.fog_of_war_background_atlas.is_some()
}

fn fog_overlay_alpha(frame: &wow_ui_sim::widget::Frame, alpha: f32) -> Option<f32> {
    let fog_alpha =
        alpha * FOG_OPACITY * frame.fog_of_war_mask_scalar.unwrap_or(1.0).clamp(0.0, 1.0);
    (fog_alpha > f32::EPSILON).then_some(fog_alpha)
}

fn fog_overlay_rects(bounds: Rectangle) -> Option<FogOverlayRects> {
    const EXPLORED_LEFT_FRACTION: f32 = 0.5;
    let explored_left_fraction = EXPLORED_LEFT_FRACTION.clamp(0.0, 1.0);
    let fog_fraction = 1.0 - explored_left_fraction;
    if fog_fraction <= f32::EPSILON {
        return None;
    }

    let fog_start_x = bounds.x + bounds.width * explored_left_fraction;
    let fog_width = bounds.width * fog_fraction;
    let fade_width = (bounds.width * FOG_EDGE_FRACTION)
        .clamp(FOG_EDGE_MIN_WIDTH, FOG_EDGE_MAX_WIDTH)
        .min(fog_width);
    let fade = (fade_width > f32::EPSILON).then(|| {
        Rectangle::new(
            Point::new(fog_start_x, bounds.y),
            Size::new(fade_width, bounds.height),
        )
    });

    let solid_start_x = fog_start_x + fade_width;
    let solid_width = bounds.x + bounds.width - solid_start_x;
    let solid = (solid_width > f32::EPSILON).then(|| {
        Rectangle::new(
            Point::new(solid_start_x, bounds.y),
            Size::new(solid_width, bounds.height),
        )
    });

    Some(FogOverlayRects { fade, solid })
}

pub(super) fn color_with_alpha(c: &wow_ui_sim::widget::Color, alpha: f32) -> [f32; 4] {
    [c.r, c.g, c.b, c.a * alpha]
}

pub(super) struct WidgetTextRenderer<'a> {
    pub(super) batch: &'a mut QuadBatch,
    pub(super) font_sys: &'a mut WowFontSystem,
    pub(super) glyph_atlas: &'a mut GlyphAtlas,
}

pub(super) struct WidgetTextLayout<'a> {
    pub(super) text: &'a str,
    pub(super) bounds: Rectangle,
    pub(super) justify_h: TextJustify,
    pub(super) justify_v: TextJustify,
    pub(super) word_wrap: bool,
    pub(super) max_lines: u32,
    pub(super) alpha: f32,
}

fn effective_word_wrap(f: &wow_ui_sim::widget::Frame, requested_word_wrap: bool) -> bool {
    requested_word_wrap && f.text_width_is_constrained()
}

fn fontstring_alpha_gradient(
    f: &wow_ui_sim::widget::Frame,
) -> Option<wow_ui_sim::widget::AlphaGradient> {
    if f.widget_type != WidgetType::FontString {
        return None;
    }
    f.alpha_gradient.as_deref().copied()
}

/// Emit text quads for a widget, extracting color/shadow from the frame.
pub(super) fn emit_widget_text_quads(
    text_renderer: &mut WidgetTextRenderer<'_>,
    f: &wow_ui_sim::widget::Frame,
    layout: WidgetTextLayout<'_>,
) {
    let clip_bounds = layout.bounds;
    let vert_before = text_renderer.batch.vertices.len();
    emit_unclipped_widget_text_quads(text_renderer, f, layout);
    clip_recent_quads(text_renderer.batch, vert_before, clip_bounds);
}

/// Cut the text drawn since `vert_before` at the left and right of `bounds`.
/// Nothing cuts it above or below: the line limit bounds the drawn lines, and
/// accents and descenders reach outside a line of the face height.
pub(super) fn clip_text_sides(batch: &mut QuadBatch, vert_before: usize, bounds: Rectangle) {
    let sides = Rectangle {
        y: f32::MIN,
        height: f32::INFINITY,
        ..bounds
    };
    clip_recent_quads(batch, vert_before, sides);
}

/// The text of a region that its rectangle does not cut.
pub(super) fn emit_unclipped_widget_text_quads(
    text_renderer: &mut WidgetTextRenderer<'_>,
    f: &wow_ui_sim::widget::Frame,
    mut layout: WidgetTextLayout<'_>,
) {
    layout.word_wrap = effective_word_wrap(f, layout.word_wrap);
    let color = color_with_alpha(&f.text_color, layout.alpha);
    let shadow = (f.shadow_color.a > 0.0).then(|| color_with_alpha(&f.shadow_color, layout.alpha));
    if widget_text_has_inline_icons(f, layout.text) {
        emit_widget_inline_text_quads(text_renderer, f, &layout, color, shadow);
    } else if !f.text_segments.is_empty() {
        emit_widget_text_segment_quads(text_renderer, f, layout, shadow);
    } else {
        emit_plain_widget_text(text_renderer, f, &layout, color, shadow);
    }
}

fn emit_plain_widget_text(
    renderer: &mut WidgetTextRenderer<'_>,
    frame: &wow_ui_sim::widget::Frame,
    layout: &WidgetTextLayout<'_>,
    color: [f32; 4],
    shadow: Option<[f32; 4]>,
) {
    let scales = atlas_scales(renderer.glyph_atlas);
    let request = plain_text_request(frame, layout, scales, (color, shadow));
    emit_styled_text_quads(
        renderer.batch,
        renderer.font_sys,
        renderer.glyph_atlas,
        request,
    );
}

/// Text without icons or color segments as drawing and hit tests lay it out.
fn plain_text_request<'a>(
    frame: &'a wow_ui_sim::widget::Frame,
    layout: &WidgetTextLayout<'a>,
    scales: (f32, f32),
    (color, shadow): ([f32; 4], Option<[f32; 4]>),
) -> StyledTextRequest<'a> {
    StyledTextRequest {
        shape: widget_text_shape(frame, layout, scales),
        style: TextStyle {
            color,
            shadow,
            shadow_offset: frame.shadow_offset,
            outline: frame.font_outline,
            justify_h: layout.justify_h,
            justify_v: layout.justify_v,
            alpha_gradient: fontstring_alpha_gradient(frame),
        },
        // The stored stripped text is that of the whole text.
        pre_stripped: frame
            .text_stripped
            .as_deref()
            .filter(|_| frame.text.as_deref() == Some(layout.text)),
    }
}

/// Screen units per font size unit of `f`. A FontString draws its glyphs and
/// inline icons at its text scale: the native font height is the logical height
/// times the text scale (clean-room answer 47). The spacing has no text scale
/// (answer 213).
fn text_pixel_scale(f: &wow_ui_sim::widget::Frame) -> f32 {
    f.effective_scale * f.text_scale.max(0.0) as f32
}

/// The raster scale of `atlas` and the pixels per unit its lines round to.
fn atlas_scales(atlas: &GlyphAtlas) -> (f32, f32) {
    (atlas.raster_scale(), atlas.line_px_per_unit())
}

fn widget_text_shape<'a>(
    frame: &'a wow_ui_sim::widget::Frame,
    layout: &WidgetTextLayout<'a>,
    (raster_scale, ppu): (f32, f32),
) -> TextLayoutCacheRequest<'a> {
    TextLayoutCacheRequest {
        text: layout.text,
        bounds: layout.bounds,
        font_path: frame.font.as_deref(),
        font_size: frame.font_size * text_pixel_scale(frame),
        word_wrap: layout.word_wrap,
        max_lines: layout.max_lines,
        spacing: frame.text_line_spacing * frame.effective_scale,
        rule: frame.drawn_line_rule(ppu),
        indent: indent_in_units(frame.indented_word_wrap, raster_scale),
    }
}

fn widget_text_has_inline_icons(f: &wow_ui_sim::widget::Frame, text: &str) -> bool {
    use wow_ui_sim::render::inline_markup::has_inline_icons;
    if f.text_segments.is_empty() {
        has_inline_icons(text)
    } else {
        f.text_segments
            .iter()
            .any(|segment| has_inline_icons(&segment.text))
    }
}

/// Text with `|T`/`|A` escapes: drawn piece by piece so the icons take room
/// in the line. Color segments, when present, give the runs.
fn emit_widget_inline_text_quads(
    text_renderer: &mut WidgetTextRenderer<'_>,
    f: &wow_ui_sim::widget::Frame,
    layout: &WidgetTextLayout<'_>,
    color: [f32; 4],
    shadow: Option<[f32; 4]>,
) {
    let runs = inline_text_runs(f, layout, color);
    let request = inline_text_request(f, layout, &runs, (&*text_renderer.glyph_atlas, shadow));
    emit_inline_markup_quads(
        text_renderer.batch,
        text_renderer.font_sys,
        text_renderer.glyph_atlas,
        &request,
        true,
    );
}

fn inline_text_runs<'a>(
    f: &'a wow_ui_sim::widget::Frame,
    layout: &WidgetTextLayout<'a>,
    color: [f32; 4],
) -> Vec<InlineTextRun<'a>> {
    if f.text_segments.is_empty() {
        return vec![InlineTextRun {
            text: layout.text,
            color,
        }];
    }
    f.text_segments
        .iter()
        .map(|segment| InlineTextRun {
            text: &segment.text,
            color: color_with_alpha(segment_color(f, segment), layout.alpha),
        })
        .collect()
}

/// Text with icons as drawing and hit tests lay it out.
fn inline_text_request<'a>(
    f: &'a wow_ui_sim::widget::Frame,
    layout: &WidgetTextLayout<'_>,
    runs: &'a [InlineTextRun<'a>],
    (atlas, shadow): (&GlyphAtlas, Option<[f32; 4]>),
) -> InlineTextRequest<'a> {
    let (raster_scale, ppu) = atlas_scales(atlas);
    InlineTextRequest {
        runs,
        bounds: layout.bounds,
        font_path: f.font.as_deref(),
        font_size: f.font_size * text_pixel_scale(f),
        icon_scale: text_pixel_scale(f),
        window: atlas.window_shape(),
        justify_h: layout.justify_h,
        justify_v: layout.justify_v,
        word_wrap: layout.word_wrap,
        max_lines: layout.max_lines,
        spacing: f.text_line_spacing * f.effective_scale,
        rule: f.drawn_line_rule(ppu),
        glyph_tex_index: GLYPH_ATLAS_TEX_INDEX,
        shadow_color: shadow,
        shadow_offset: f.shadow_offset,
        outline: f.font_outline,
        alpha: layout.alpha * f.text_color.a,
        indent: indent_in_units(f.indented_word_wrap, raster_scale),
    }
}

fn emit_widget_text_segment_quads(
    text_renderer: &mut WidgetTextRenderer<'_>,
    f: &wow_ui_sim::widget::Frame,
    layout: WidgetTextLayout<'_>,
    shadow: Option<[f32; 4]>,
) {
    let font_size = f.font_size * text_pixel_scale(f);
    let rule = f.drawn_line_rule(text_renderer.glyph_atlas.line_px_per_unit());
    let spacing = f.text_line_spacing * f.effective_scale;
    let Some(line) = line_metrics(font_size, spacing, rule) else {
        return;
    };
    let face = TextFace {
        path: f.font.as_deref(),
        size: font_size,
        outline: f.font_outline,
        rule,
        window: text_renderer.glyph_atlas.window_shape(),
    };
    let line_height = line.height;
    let atlas = &text_renderer.glyph_atlas;
    let left = atlas.text_sides(layout.bounds, TextJustify::Left, rule).x;
    let mut x = left;
    let mut y = layout.bounds.y;
    let right = layout.bounds.x + layout.bounds.width;
    let mut gradient = fontstring_alpha_gradient(f);

    let mut chunks = segment_chunks(f).peekable();
    while let Some((color, chunk)) = chunks.next() {
        let color = color_with_alpha(color, layout.alpha);
        let after = chunks.peek().and_then(|(_, next)| next.chars().next());
        let width = text_renderer
            .font_sys
            .measure_text_advance((chunk, after), &face);
        if starts_new_segment_line(&layout, chunk, x, width, right) {
            x = left;
            y += line_height + line.spacing;
        }
        let start = Point::new(text_renderer.glyph_atlas.text_start(x, rule), y);
        let bounds = Rectangle::new(start, Size::new(width.max(1.0), line_height));
        emit_text_segment_chunk(
            text_renderer,
            f,
            chunk,
            bounds,
            font_size,
            color,
            shadow,
            gradient,
        );
        if let Some(gradient) = gradient.as_mut() {
            gradient.start -= wow_ui_sim::render::strip_wow_markup(chunk).chars().count() as f32;
        }
        x += width;
    }
}

/// The chunks of the color segments of `f` in reading order.
fn segment_chunks(
    f: &wow_ui_sim::widget::Frame,
) -> impl Iterator<Item = (&wow_ui_sim::widget::Color, &str)> {
    f.text_segments.iter().flat_map(move |segment| {
        text_chunks(&segment.text).map(move |chunk| (segment_color(f, segment), chunk))
    })
}

fn segment_color<'a>(
    f: &'a wow_ui_sim::widget::Frame,
    segment: &'a wow_ui_sim::widget::TextSegment,
) -> &'a wow_ui_sim::widget::Color {
    segment.color.as_ref().unwrap_or(&f.text_color)
}

fn starts_new_segment_line(
    layout: &WidgetTextLayout<'_>,
    chunk: &str,
    x: f32,
    width: f32,
    right: f32,
) -> bool {
    layout.word_wrap && x > layout.bounds.x && x + width > right && !chunk.trim().is_empty()
}

fn emit_text_segment_chunk(
    text_renderer: &mut WidgetTextRenderer<'_>,
    f: &wow_ui_sim::widget::Frame,
    chunk: &str,
    bounds: Rectangle,
    font_size: f32,
    color: [f32; 4],
    shadow: Option<[f32; 4]>,
    alpha_gradient: Option<wow_ui_sim::widget::AlphaGradient>,
) {
    let rule = f.drawn_line_rule(text_renderer.glyph_atlas.line_px_per_unit());
    emit_text_quads(
        text_renderer.batch,
        text_renderer.font_sys,
        text_renderer.glyph_atlas,
        wow_ui_sim::render::glyph::StyledTextRequest {
            shape: segment_chunk_shape(f, chunk, bounds, (font_size, rule)),
            style: wow_ui_sim::render::glyph::TextStyle {
                color,
                justify_h: TextJustify::Left,
                justify_v: TextJustify::Center,
                shadow,
                shadow_offset: f.shadow_offset,
                outline: f.font_outline,
                alpha_gradient,
            },
            pre_stripped: None,
        },
        GLYPH_ATLAS_TEX_INDEX,
    );
}

/// The layout of one unwrapped chunk of a color segment of `f`.
fn segment_chunk_shape<'a>(
    f: &'a wow_ui_sim::widget::Frame,
    chunk: &'a str,
    bounds: Rectangle,
    (font_size, rule): (f32, LineRule),
) -> wow_ui_sim::render::glyph::TextLayoutCacheRequest<'a> {
    wow_ui_sim::render::glyph::TextLayoutCacheRequest {
        text: chunk,
        bounds,
        font_path: f.font.as_deref(),
        font_size,
        word_wrap: false,
        max_lines: 0,
        spacing: 0.0,
        rule,
        indent: 0.0,
    }
}

fn text_chunks(text: &str) -> impl Iterator<Item = &str> {
    text.split_inclusive(char::is_whitespace)
}

pub struct FrameQuadEmit<'a> {
    pub id: u64,
    pub widget: &'a wow_ui_sim::widget::Frame,
    pub bounds: Rectangle,
    pub clip_bounds: Option<Rectangle>,
    pub pressed_frame: Option<u64>,
    pub hovered_frame: Option<u64>,
    pub message_frames: Option<
        &'a std::collections::HashMap<u64, wow_ui_sim::lua_api::message_frame::MessageFrameData>,
    >,
    pub tooltip_data: Option<&'a std::collections::HashMap<u64, TooltipRenderData>>,
    pub quest_blobs:
        Option<&'a std::collections::HashMap<u64, wow_ui_sim::lua_api::state::QuestBlobState>>,
    pub registry: &'a wow_ui_sim::widget::WidgetRegistry,
    pub elapsed_secs: f64,
    pub eff_alpha: f32,
}

/// Whether a region can draw outside its rect with triangles that are not
/// axis-aligned: lines and deformed textures. A clip must cut their triangles,
/// and their rect alone cannot show that a clip hides them.
pub(super) fn needs_triangle_clip(frame: &wow_ui_sim::widget::Frame) -> bool {
    frame.widget_type == WidgetType::Line || texture_is_deformed(frame)
}

/// Emit quads for a single visible frame based on its widget type.
///
/// `eff_alpha` is the effective alpha from the ancestor chain (`parent_alpha * f.alpha`),
/// matching WoW's `GetEffectiveAlpha()` behavior where parent alpha dims all descendants.
pub fn emit_frame_quads(
    batch: &mut QuadBatch,
    text_ctx: &mut Option<(&mut WowFontSystem, &mut GlyphAtlas)>,
    frame: FrameQuadEmit<'_>,
) {
    if let Some((_, glyph_atlas)) = text_ctx {
        glyph_atlas.item_quality_overrides = frame.registry.item_quality_overrides;
    }
    let vert_before = batch.vertices.len();
    // A native backdrop is below everything else the frame draws, for every
    // widget type that has one.
    if frame.widget.backdrop.enabled {
        backdrop::emit_backdrop_quads(batch, frame.bounds, frame.widget, frame.eff_alpha);
    }
    dispatch_widget_quads(batch, text_ctx, &frame);
    let map = region_transform(frame.registry, frame.id, frame.bounds);
    if let Some(map) = &map {
        transform_vertices(&mut batch.vertices[vert_before..], map);
    }
    let cut = apply_region_masks(batch, &frame, map.as_ref(), vert_before);
    let triangles = cut || draws_deformed(frame.widget, map.as_ref());
    clip_region_quads(batch, &frame, triangles, vert_before);

    let blob_start = batch.vertices.len();
    emit_quest_blob_quads(batch, &frame);
    if let Some(map) = &map {
        transform_vertices(&mut batch.vertices[blob_start..], map);
    }
}

/// Whether the drawn quads of the region are not upright rects.
pub(super) fn draws_deformed(widget: &wow_ui_sim::widget::Frame, map: Option<&Affine2>) -> bool {
    needs_triangle_clip(widget) || map.is_some_and(|map| !map.keeps_upright())
}

/// `triangles` says that the region is not drawn as upright quads.
fn clip_region_quads(
    batch: &mut QuadBatch,
    frame: &FrameQuadEmit<'_>,
    triangles: bool,
    vert_before: usize,
) {
    let Some(clip_bounds) = frame.clip_bounds else {
        return;
    };
    if triangles {
        clip_deformed_texture(batch, vert_before, clip_bounds);
    } else {
        clip_recent_quads(batch, vert_before, clip_bounds);
    }
}

fn dispatch_widget_quads(
    batch: &mut QuadBatch,
    text_ctx: &mut Option<(&mut WowFontSystem, &mut GlyphAtlas)>,
    frame: &FrameQuadEmit<'_>,
) {
    if let Some(part) = frame.registry.cooldown_part(frame.widget) {
        return cooldown::emit_cooldown_part(batch, text_ctx, frame, part);
    }
    match frame.widget.widget_type {
        WidgetType::Frame | WidgetType::StatusBar => {
            build_frame_quads(batch, frame.bounds, frame.widget, frame.eff_alpha)
        }
        WidgetType::MessageFrame => emit_message_frame_quads(batch, text_ctx, frame),
        WidgetType::GameTooltip => emit_tooltip_quads(batch, text_ctx, frame),
        WidgetType::Texture => emit_texture_region_quads(batch, frame),
        WidgetType::FontString => emit_fontstring_quads(batch, text_ctx, frame),
        _ => dispatch_other_quads(batch, text_ctx, frame),
    }
}

fn dispatch_other_quads(
    batch: &mut QuadBatch,
    text_ctx: &mut Option<(&mut WowFontSystem, &mut GlyphAtlas)>,
    frame: &FrameQuadEmit<'_>,
) {
    let (widget, alpha) = (frame.widget, frame.eff_alpha);
    match widget.widget_type {
        WidgetType::Minimap => build_minimap_quads(batch, frame.bounds, widget, alpha),
        WidgetType::Button => button::emit_button_quads_with_text(batch, text_ctx, frame),
        WidgetType::SimpleHTML => {
            super::simple_html_render::emit_simple_html(batch, text_ctx, frame)
        }
        WidgetType::CheckButton => button::emit_checkbutton_quads(batch, text_ctx, frame),
        WidgetType::EditBox => {
            button::emit_editbox_with_text(batch, frame.bounds, widget, text_ctx, alpha)
        }
        WidgetType::Cooldown => cooldown::emit_cooldown_quads(batch, frame),
        WidgetType::Line => {
            super::quad_builders_line::build_line_quads(batch, widget, frame.registry, alpha)
        }
        _ => {}
    }
}

fn emit_tooltip_quads(
    batch: &mut QuadBatch,
    text_ctx: &mut Option<(&mut WowFontSystem, &mut GlyphAtlas)>,
    frame: &FrameQuadEmit<'_>,
) {
    super::tooltip::build_tooltip_quads(
        super::tooltip::TooltipRender {
            batch,
            bounds: frame.bounds,
            tooltip_data: frame.tooltip_data,
            id: frame.id,
            eff_alpha: frame.eff_alpha,
            eff_scale: frame.widget.effective_scale,
            draw_background: !frame.widget.children_keys.contains_key("NineSlice"),
            has_backdrop: frame.widget.backdrop.enabled,
        },
        text_ctx,
    );
}

fn emit_message_frame_quads(
    batch: &mut QuadBatch,
    text_ctx: &mut Option<(&mut WowFontSystem, &mut GlyphAtlas)>,
    frame: &FrameQuadEmit<'_>,
) {
    build_frame_quads(batch, frame.bounds, frame.widget, frame.eff_alpha);
    if let Some((fs, ga)) = text_ctx
        && let Some(mf_map) = frame.message_frames
    {
        let mut render = MessageFrameTextRenderer {
            batch,
            font_sys: fs,
            glyph_atlas: ga,
        };
        emit_message_frame_text(
            &mut render,
            frame.widget,
            frame.id,
            frame.bounds,
            mf_map,
            frame.eff_alpha,
            frame.elapsed_secs,
        );
    }
}

fn emit_texture_region_quads(batch: &mut QuadBatch, frame: &FrameQuadEmit<'_>) {
    if frame.widget.is_mask {
        return;
    }
    if is_inactive_button_highlight_texture(frame) {
        return;
    }
    build_texture_quads(
        batch,
        frame.bounds,
        frame.widget,
        texture_render_alpha(frame.widget, frame.registry, frame.eff_alpha),
    );
}

/// Cut a drawn texture or line by its masks. Returns whether a mask cut
/// triangles, so that the drawn vertices are no longer upright quads.
///
/// INFERRED: a mask cuts a line at its screen rect, as it cuts a texture.
fn apply_region_masks(
    batch: &mut QuadBatch,
    frame: &FrameQuadEmit<'_>,
    map: Option<&Affine2>,
    vert_before: usize,
) -> bool {
    let maskable = matches!(
        frame.widget.widget_type,
        WidgetType::Texture | WidgetType::Line
    );
    let drawn = batch.vertices.len() > vert_before;
    if !maskable || !drawn || frame.widget.mask_textures.is_empty() {
        return false;
    }
    // Every shown mask of the region cuts it (clean-room 188), and their
    // coverages multiply (INFERRED). Only the own shown flag of a mask counts:
    // a hidden parent and alpha do not. A hidden mask takes no slot.
    let masks = frame.widget.mask_textures.iter().take(MASK_TEXTURE_LIMIT);
    let shown = |id: &u64| frame.registry.get(*id).is_some_and(|mask| mask.visible);
    let mut triangles = false;
    for mask in masks.copied().filter(shown).enumerate() {
        let animated = mask_transform(frame.registry, mask.1);
        // Only the first still mask keeps upright quads.
        triangles |= mask.0 > 0 || animated.is_some();
        match animated {
            Some(mask_map) => apply_animated_mask(batch, frame, mask, mask_map, vert_before),
            None => apply_still_mask(batch, frame, map, mask, vert_before),
        }
    }
    triangles
}

fn apply_still_mask(
    batch: &mut QuadBatch,
    frame: &FrameQuadEmit<'_>,
    map: Option<&Affine2>,
    (slot, mask_id): (usize, u64),
    vert_before: usize,
) {
    let registry = frame.registry;
    if slot > 0 || draws_deformed(frame.widget, map) {
        apply_mask_to_deformed_texture(batch, vert_before, (slot, mask_id), registry);
    } else {
        let bounds = map.map_or(frame.bounds, |map| transformed_bounds(map, frame.bounds));
        apply_mask_texture(batch, vert_before, bounds, &[mask_id], registry);
    }
}

/// Cut by a mask that an animation changes: take the region into the space of
/// the laid out mask, cut it there and take it back.
fn apply_animated_mask(
    batch: &mut QuadBatch,
    frame: &FrameQuadEmit<'_>,
    mask: (usize, u64),
    mask_map: Affine2,
    vert_before: usize,
) {
    let Some(inverse) = mask_map.inverse() else {
        hide_region_quads(batch, vert_before);
        return;
    };
    transform_vertices(&mut batch.vertices[vert_before..], &inverse);
    apply_mask_to_deformed_texture(batch, vert_before, mask, frame.registry);
    transform_vertices(&mut batch.vertices[vert_before..], &mask_map);
}

fn is_inactive_button_highlight_texture(frame: &FrameQuadEmit<'_>) -> bool {
    if frame.widget.parent_key.as_deref() != Some("HighlightTexture") {
        return false;
    }
    let Some(parent_id) = frame.widget.parent_id else {
        return false;
    };
    let Some(parent) = frame.registry.get(parent_id) else {
        return false;
    };
    if !matches!(
        parent.widget_type,
        WidgetType::Button | WidgetType::CheckButton
    ) {
        return false;
    }
    // Hover render goes through `append_hover_highlight` (overlay batch); the
    // generic draw loop must treat the slot child as inactive so additive
    // blending is applied once. Locked highlights bypass the suppression and
    // render through the generic loop because no hover state will toggle them.
    !parent.highlight_locked
}

fn emit_fontstring_quads(
    batch: &mut QuadBatch,
    text_ctx: &mut Option<(&mut WowFontSystem, &mut GlyphAtlas)>,
    frame: &FrameQuadEmit<'_>,
) {
    if !is_tooltip_line_frame(frame)
        && let Some((fs, ga)) = text_ctx
        && let Some(ref txt) = frame.widget.text
    {
        let bounds = button::button_text_bounds(frame);
        let line = one_line((fs, ga), frame.widget, txt, bounds);
        let presentation = (frame.eff_alpha, ga.line_px_per_unit());
        let mut layout = fontstring_text_layout(frame.widget, txt, bounds, presentation);
        if let Some(line) = &line {
            show_one_line(&mut layout, frame.widget, line);
        }
        let mut text_renderer = WidgetTextRenderer {
            batch,
            font_sys: fs,
            glyph_atlas: ga,
        };
        emit_fontstring_text(&mut text_renderer, frame.widget, layout);
    }
}

fn emit_fontstring_text(
    text_renderer: &mut WidgetTextRenderer<'_>,
    f: &wow_ui_sim::widget::Frame,
    layout: WidgetTextLayout<'_>,
) {
    let atlas = &text_renderer.glyph_atlas;
    let rule = f.drawn_line_rule(atlas.line_px_per_unit());
    let sides = atlas.text_sides(layout.bounds, layout.justify_h, rule);
    let vert_before = text_renderer.batch.vertices.len();
    emit_unclipped_widget_text_quads(text_renderer, f, layout);
    clip_text_sides(text_renderer.batch, vert_before, sides);
}

/// What FontString `f` with the rectangle `bounds` draws, cut with "..." where
/// it does not fit (answers 205 and 206). The limits are those of
/// `IsTruncated()`.
fn one_line(
    (fonts, atlas): (&mut WowFontSystem, &mut GlyphAtlas),
    f: &wow_ui_sim::widget::Frame,
    text: &str,
    bounds: Rectangle,
) -> Option<std::sync::Arc<DrawnLine>> {
    if f.widget_type != WidgetType::FontString {
        return None;
    }
    let width = constrained_width(f, || bounds.width);
    let text_scale = (f.text_scale as f32).max(f32::MIN_POSITIVE);
    let pixels_per_unit = atlas.raster_scale() * f.effective_scale;
    let line = Line {
        text,
        face: TextFace {
            path: f.font.as_deref(),
            size: f.font_size,
            outline: f.font_outline,
            rule: f.measured_line_rule(atlas.line_px_per_unit()),
            window: atlas.window_shape(),
        },
        width: width.map(|width| width / text_scale),
        lines: permitted_lines(
            f,
            bounding_height(f, bounds.height),
            atlas.line_px_per_unit(),
        ),
        word_wrap: f.word_wrap,
        non_space_wrap: non_space_wraps(f),
        indent: indent_in_units(f.indented_word_wrap, pixels_per_unit) / text_scale,
    };
    Some(atlas.drawn_line(fonts, &line))
}

/// Draw `line` in place of the text. A cut line of a FontString whose width
/// the text sets can be wider than it: nothing clips it then.
fn show_one_line<'a>(
    layout: &mut WidgetTextLayout<'a>,
    f: &wow_ui_sim::widget::Frame,
    line: &'a DrawnLine,
) {
    layout.text = &line.text;
    let extra = line.width * text_pixel_scale(f) - layout.bounds.width;
    if line.cut.is_none() || f.text_width_is_constrained() || extra <= 0.0 {
        return;
    }
    layout.bounds.x -= match layout.justify_h {
        TextJustify::Left => 0.0,
        TextJustify::Center => extra / 2.0,
        TextJustify::Right => extra,
    };
    layout.bounds.width += extra;
}

/// The layout of the text of FontString `f` with the rectangle `bounds`.
fn fontstring_text_layout<'a>(
    f: &wow_ui_sim::widget::Frame,
    text: &'a str,
    bounds: Rectangle,
    (alpha, ppu): (f32, f32),
) -> WidgetTextLayout<'a> {
    WidgetTextLayout {
        text,
        bounds: fontstring_line_bounds(f, bounds, ppu),
        justify_h: f.justify_h,
        justify_v: f.justify_v,
        word_wrap: f.word_wrap || non_space_wraps(f),
        max_lines: laid_out_lines(f, bounding_height(f, bounds.height), ppu),
        alpha,
    }
}

/// Where the FontString `f` with the rectangle `bounds` draws each of `spans`
/// of its visible text, and the span that the dots cut, if one. Color segments
/// without icons are drawn chunk by chunk and have no rectangles.
pub(super) fn fontstring_span_rects(
    (fonts, atlas): (&mut WowFontSystem, &mut GlyphAtlas),
    f: &wow_ui_sim::widget::Frame,
    bounds: Rectangle,
    spans: &[std::ops::Range<usize>],
) -> (Vec<SpanRect>, Option<usize>) {
    let Some(text) = f.text.as_deref() else {
        return (Vec::new(), None);
    };
    let line = one_line((&mut *fonts, &mut *atlas), f, text, bounds);
    let presentation = (1.0, atlas.line_px_per_unit());
    let mut layout = fontstring_text_layout(f, text, bounds, presentation);
    if let Some(line) = &line {
        show_one_line(&mut layout, f, line);
    }
    let cut = line.as_ref().and_then(|line| line.cut);
    let cut_span = cut.and_then(|cut| spans.iter().position(|span| cut_runs_through(span, cut)));
    let rects = layout_span_rects((fonts, atlas), f, layout, &clamp_spans(spans, cut));
    (rects, cut_span)
}

/// The rectangles of `spans` in the text that `layout` draws.
fn layout_span_rects(
    (fonts, atlas): (&mut WowFontSystem, &mut GlyphAtlas),
    f: &wow_ui_sim::widget::Frame,
    mut layout: WidgetTextLayout<'_>,
    spans: &[std::ops::Range<usize>],
) -> Vec<SpanRect> {
    let text = layout.text;
    layout.word_wrap = effective_word_wrap(f, layout.word_wrap);
    let color = color_with_alpha(&f.text_color, layout.alpha);
    if widget_text_has_inline_icons(f, text) {
        let runs = inline_text_runs(f, &layout, color);
        let request = inline_text_request(f, &layout, &runs, (&*atlas, None));
        inline_text_span_rects(fonts, atlas, &request, true, spans)
    } else if f.text_segments.is_empty() {
        let scales = atlas_scales(atlas);
        let request = plain_text_request(f, &layout, scales, (color, None));
        styled_text_span_rects(fonts, atlas, request, spans)
    } else {
        Vec::new()
    }
}

fn cut_runs_through(span: &std::ops::Range<usize>, cut: Cut) -> bool {
    span.start <= cut.kept && cut.kept < span.end
}

/// Keep the spans of hidden text off the dots. A link that the cut runs through
/// keeps its visible part and the dots.
fn clamp_spans(spans: &[std::ops::Range<usize>], cut: Option<Cut>) -> Vec<std::ops::Range<usize>> {
    let Some(cut) = cut else {
        return spans.to_vec();
    };
    let clamp = |span: &std::ops::Range<usize>| {
        if cut_runs_through(span, cut) {
            span.start..cut.kept + cut.dots
        } else {
            span.start.min(cut.kept)..span.end.min(cut.kept)
        }
    };
    spans.iter().map(clamp).collect()
}

// A FontString with an explicit sub-line height still paints one full line,
// aligned to its declared rectangle. Keep the layout/API rectangle unchanged.
pub(super) fn fontstring_line_bounds(
    f: &wow_ui_sim::widget::Frame,
    mut bounds: Rectangle,
    ppu: f32,
) -> Rectangle {
    let font_size = f.font_size * text_pixel_scale(f);
    let Some(line_height) = line_height(font_size, f.drawn_line_rule(ppu)) else {
        return bounds;
    };
    if bounds.height <= 0.0 || bounds.height >= line_height {
        return bounds;
    }
    let extra = line_height - bounds.height;
    bounds.y -= match f.justify_v {
        TextJustify::Left => 0.0,
        TextJustify::Center => extra / 2.0,
        TextJustify::Right => extra,
    };
    bounds.height = line_height;
    bounds
}

fn is_tooltip_line_frame(frame: &FrameQuadEmit<'_>) -> bool {
    let Some(parent_id) = frame.widget.parent_id else {
        return false;
    };
    let Some(parent) = frame.registry.get(parent_id) else {
        return false;
    };
    parent.widget_type == WidgetType::GameTooltip
        && frame
            .widget
            .parent_key
            .as_deref()
            .is_some_and(is_tooltip_line_parent_key)
}

fn is_tooltip_line_parent_key(parent_key: &str) -> bool {
    parent_key
        .strip_prefix("TextLeft")
        .or_else(|| parent_key.strip_prefix("TextRight"))
        .is_some_and(|suffix| !suffix.is_empty() && suffix.chars().all(|ch| ch.is_ascii_digit()))
}

fn emit_quest_blob_quads(batch: &mut QuadBatch, frame: &FrameQuadEmit<'_>) {
    let Some(quest_blobs) = frame.quest_blobs else {
        return;
    };
    let Some(blob_state) = quest_blobs.get(&frame.id) else {
        return;
    };
    if blob_state.map_id == 0 {
        return;
    }
    for polygon in &blob_state.scenario_polygons {
        emit_styled_quest_blob(batch, frame, blob_state, polygon);
    }
    for &quest_id in &blob_state.active_quests {
        for blob in
            wow_ui_sim::quest_poi_blobs::get_quest_blobs_for_map(quest_id, blob_state.map_id)
        {
            emit_styled_quest_blob(batch, frame, blob_state, blob.vertices);
        }
    }
}

fn emit_styled_quest_blob(
    batch: &mut QuadBatch,
    frame: &FrameQuadEmit<'_>,
    style: &wow_ui_sim::lua_api::state::QuestBlobState,
    vertices: &[(f32, f32)],
) {
    let fill_alpha = style.fill_opacity() * frame.eff_alpha;
    if fill_alpha > 0.0 {
        emit_blob_polygon(
            batch,
            frame.bounds,
            vertices,
            style.fill_texture.as_deref(),
            fill_alpha,
        );
    }
    emit_styled_blob_border(batch, frame, style, vertices);
}

fn emit_styled_blob_border(
    batch: &mut QuadBatch,
    frame: &FrameQuadEmit<'_>,
    style: &wow_ui_sim::lua_api::state::QuestBlobState,
    vertices: &[(f32, f32)],
) {
    let border_alpha = style.border_opacity() * frame.eff_alpha;
    let Some(path) = style.border_texture.as_deref() else {
        return;
    };
    let Some(scalar) = style.border_scalar.filter(|n| *n > 0.0) else {
        return;
    };
    if border_alpha > 0.0 {
        emit_blob_border(
            batch,
            frame.bounds,
            vertices,
            path,
            scalar as f32,
            border_alpha,
        );
    }
}

// INFERRED (R88h109): use the supplied scalar as the logical stroke thickness.
// The native border extrusion and UV mapping remain unknown.
fn emit_blob_border(
    batch: &mut QuadBatch,
    bounds: Rectangle,
    vertices: &[(f32, f32)],
    path: &str,
    thickness: f32,
    alpha: f32,
) {
    if vertices.len() < 3 {
        return;
    }
    let position = |(u, v): (f32, f32)| [bounds.x + u * bounds.width, bounds.y + v * bounds.height];
    for (a, b) in vertices.iter().zip(vertices.iter().cycle().skip(1)) {
        let a = position(*a);
        let b = position(*b);
        emit_blob_border_edge(batch, a, b, path, thickness, alpha);
    }
}

fn emit_blob_border_edge(
    batch: &mut QuadBatch,
    a: [f32; 2],
    b: [f32; 2],
    path: &str,
    thickness: f32,
    alpha: f32,
) {
    let dx = b[0] - a[0];
    let dy = b[1] - a[1];
    let length = dx.hypot(dy);
    if length == 0.0 {
        return;
    }
    let offset = [-dy / length * thickness, dx / length * thickness];
    let shifted = |p: [f32; 2]| [p[0] + offset[0], p[1] + offset[1]];
    let color = [1.0, 1.0, 1.0, alpha];
    for (positions, uvs) in [
        ([a, b, shifted(b)], [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0]]),
        (
            [a, shifted(b), shifted(a)],
            [[0.0, 0.0], [1.0, 1.0], [0.0, 1.0]],
        ),
    ] {
        batch.push_textured_triangle_path(positions, uvs, path, color, BlendMode::Alpha);
    }
}

fn emit_blob_polygon(
    batch: &mut QuadBatch,
    bounds: Rectangle,
    vertices: &[(f32, f32)],
    fill_texture: Option<&str>,
    alpha: f32,
) {
    if vertices.len() < 3 {
        return;
    }

    let color = [1.0, 1.0, 1.0, alpha];
    for i in 1..vertices.len() - 1 {
        let triangle = [vertices[0], vertices[i], vertices[i + 1]];
        let positions =
            triangle.map(|(u, v)| [bounds.x + u * bounds.width, bounds.y + v * bounds.height]);
        let uvs = triangle.map(|(u, v)| [u, v]);
        if let Some(path) = fill_texture {
            batch.push_textured_triangle_path(positions, uvs, path, color, BlendMode::Alpha);
        } else {
            batch.push_solid_triangle(positions, color);
        }
    }
}

#[cfg(test)]
#[path = "quad_builders_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "quad_builders_alpha_gradient_tests.rs"]
mod alpha_gradient_tests;
