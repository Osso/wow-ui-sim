use std::borrow::Cow;
use std::collections::hash_map::Entry;

use iced::Rectangle;

use super::{
    CachedLayoutRun, GlyphAtlas, GlyphCacheEmitRequest, PixelGrid, ShapeCacheEntry,
    TextShapeRequest, emit_glyphs_from_cache, extract_layout_runs, shape_cache_hash,
    shape_text_to_runs, shaped_text_total_height,
};
use crate::render::font::{
    LineRule, TextFace, WowFontSystem, line_height, line_metrics, shadow_room,
};
use crate::render::inline_markup::WindowShape;
use crate::render::shader::QuadBatch;
use wow_ui_sim::widget::{TextJustify, TextOutline};

/// Emit text quads into a QuadBatch.
///
/// Shapes the text, rasterizes glyphs into the atlas, and pushes textured quads.
/// The glyph atlas texture must be uploaded separately via `GlyphAtlas::texture_data()`.
pub fn emit_text_quads(
    batch: &mut QuadBatch,
    font_system: &mut WowFontSystem,
    glyph_atlas: &mut GlyphAtlas,
    request: StyledTextRequest<'_>,
    glyph_tex_index: i32,
) {
    emit_colored_text_quads(
        batch,
        font_system,
        glyph_atlas,
        request,
        glyph_tex_index,
        &[],
    );
}

/// [`emit_text_quads`] for text whose color escapes the caller has already
/// read into `colors`.
pub fn emit_colored_text_quads(
    batch: &mut QuadBatch,
    font_system: &mut WowFontSystem,
    glyph_atlas: &mut GlyphAtlas,
    request: StyledTextRequest<'_>,
    glyph_tex_index: i32,
    colors: &[sim_render::wow_markup::InlineColorChange],
) {
    let Some(stripped) = paintable_text(&request.shape, request.pre_stripped) else {
        return;
    };
    let bounds = request.shape.bounds;
    let grid = glyph_atlas.pixel_grid(request.shape.rule);
    let shape = TextLayoutCacheRequest {
        text: &stripped,
        ..request.shape
    };
    let look = request.style.look();
    let layout = cached_text_layout(glyph_atlas, font_system, (shape, look));
    let pass = TextPassContext {
        glyph_tex_index,
        ..styled_text_pass(bounds, &layout, &request.style, grid)
    };
    paint_styled_text(
        batch,
        glyph_atlas,
        font_system,
        &pass,
        &request.style,
        colors,
    );
}

pub struct StyledTextRequest<'a> {
    pub shape: TextLayoutCacheRequest<'a>,
    pub style: TextStyle,
    pub pre_stripped: Option<&'a str>,
}

pub struct TextStyle {
    pub color: [f32; 4],
    pub shadow: Option<[f32; 4]>,
    /// The numbers of `SetShadowOffset`, y pointing up.
    pub shadow_offset: (f32, f32),
    pub outline: wow_ui_sim::widget::TextOutline,
    pub justify_h: TextJustify,
    pub justify_v: TextJustify,
    pub alpha_gradient: Option<wow_ui_sim::widget::AlphaGradient>,
}

/// The outline and the numbers of `SetShadowOffset`: both take room in a line.
pub type LetterLook = (TextOutline, (f32, f32));

impl TextStyle {
    pub(super) fn look(&self) -> LetterLook {
        (self.outline, self.shadow_offset)
    }
}

pub fn emit_styled_text_quads(
    batch: &mut QuadBatch,
    font_system: &mut WowFontSystem,
    glyph_atlas: &mut GlyphAtlas,
    request: StyledTextRequest<'_>,
) {
    let bounds = request.shape.bounds;
    let grid = glyph_atlas.pixel_grid(request.shape.rule);
    let (shape, style) = (request.shape, request.style);
    let shape = (shape, style.look());
    let Some((layout, colors)) =
        laid_out_styled_text(glyph_atlas, font_system, shape, request.pre_stripped)
    else {
        return;
    };
    let pass = styled_text_pass(bounds, &layout, &style, grid);
    paint_styled_text(batch, glyph_atlas, font_system, &pass, &style, &colors);
}

/// The layout of the text a styled request draws and its `|c` changes, or
/// `None` when it draws nothing.
pub(super) fn laid_out_styled_text(
    glyph_atlas: &mut GlyphAtlas,
    font_system: &mut WowFontSystem,
    (shape, look): (TextLayoutCacheRequest<'_>, LetterLook),
    pre_stripped: Option<&str>,
) -> Option<(
    CachedTextLayout,
    Vec<sim_render::wow_markup::InlineColorChange>,
)> {
    if !can_emit_text(&shape) {
        return None;
    }
    let (visible, colors) = styled_visible_text(
        shape.text,
        pre_stripped,
        &glyph_atlas.item_quality_overrides,
    );
    if visible.is_empty() {
        return None;
    }
    let shape = TextLayoutCacheRequest {
        text: &visible,
        ..shape
    };
    let layout = cached_text_layout(glyph_atlas, font_system, (shape, look));
    Some((layout, colors))
}

fn styled_visible_text<'a>(
    text: &'a str,
    pre_stripped: Option<&'a str>,
    overrides: &sim_render::wow_markup::QualityOverrides,
) -> (Cow<'a, str>, Vec<sim_render::wow_markup::InlineColorChange>) {
    if text.contains("|c") || text.contains("|C") {
        let (visible, colors) = sim_render::wow_markup::strip_markup_with_colors(text, overrides);
        (Cow::Owned(visible), colors)
    } else {
        (stripped_text(text, pre_stripped), Vec::new())
    }
}

fn styled_text_pass<'a>(
    bounds: Rectangle,
    layout: &'a CachedTextLayout,
    style: &TextStyle,
    grid: PixelGrid,
) -> TextPassContext<'a> {
    TextPassContext {
        runs: &layout.runs,
        bounds,
        y_offset: vertical_text_offset(style.justify_v, bounds.height, layout.total_height)
            + grid.units(outline_drop(style.outline)),
        justify_h: style.justify_h,
        glyph_tex_index: crate::render::shader::GLYPH_ATLAS_TEX_INDEX,
        alpha_gradient: style.alpha_gradient,
        grid,
    }
}

fn paint_styled_text(
    batch: &mut QuadBatch,
    glyph_atlas: &mut GlyphAtlas,
    font_system: &mut WowFontSystem,
    pass: &TextPassContext<'_>,
    style: &TextStyle,
    colors: &[sim_render::wow_markup::InlineColorChange],
) {
    emit_outline_text_pass(
        batch,
        glyph_atlas,
        font_system,
        pass,
        style.outline,
        style.color[3],
    );
    emit_shadow_text_pass(
        batch,
        glyph_atlas,
        font_system,
        pass,
        style.shadow,
        style.shadow_offset,
    );
    let paint = TextPaint::inline(style.color, colors);
    emit_glyph_paint(batch, glyph_atlas, font_system, pass, paint);
}

/// Geometry settings and current paint for an already prepared full-content buffer.
pub struct PreparedBufferTextRequest<'a> {
    pub buffer: &'a cosmic_text::Buffer,
    /// The text of `buffer` with its markup, for the `|c` colors.
    pub marked_text: &'a str,
    pub bounds: Rectangle,
    pub spacing: f32,
    /// The line rule `buffer` was shaped with.
    pub rule: LineRule,
    pub justify_h: TextJustify,
    pub justify_v: TextJustify,
    pub color: [f32; 4],
    pub glyph_tex_index: i32,
    pub shadow_color: Option<[f32; 4]>,
    /// The numbers of `SetShadowOffset`, y pointing up.
    pub shadow_offset: (f32, f32),
    pub outline: wow_ui_sim::widget::TextOutline,
}

fn prepared_total_height(request: &PreparedBufferTextRequest<'_>) -> f32 {
    let line_height = request.buffer.metrics().line_height;
    shaped_text_total_height(request.buffer, None, 0, line_height, request.spacing)
}

/// Emit every prepared run without reshaping or limiting it to the viewport.
/// The caller clips the emitted quads after full-content alignment.
pub fn emit_prepared_buffer_text_quads(
    batch: &mut QuadBatch,
    font_system: &mut WowFontSystem,
    glyph_atlas: &mut GlyphAtlas,
    request: PreparedBufferTextRequest<'_>,
) {
    let runs = extract_layout_runs(
        font_system,
        request.buffer,
        None,
        0,
        request.spacing,
        glyph_atlas.raster_scale,
        request.rule,
    );
    let total_height = prepared_total_height(&request);
    let grid = glyph_atlas.pixel_grid(request.rule);
    let pass = TextPassContext {
        runs: &runs,
        bounds: request.bounds,
        y_offset: vertical_text_offset(request.justify_v, request.bounds.height, total_height)
            + grid.units(outline_drop(request.outline)),
        justify_h: request.justify_h,
        glyph_tex_index: request.glyph_tex_index,
        alpha_gradient: None,
        grid,
    };
    paint_prepared_text(batch, glyph_atlas, font_system, &pass, &request);
}

fn paint_prepared_text(
    batch: &mut QuadBatch,
    glyph_atlas: &mut GlyphAtlas,
    font_system: &mut WowFontSystem,
    pass: &TextPassContext<'_>,
    request: &PreparedBufferTextRequest<'_>,
) {
    emit_outline_text_pass(
        batch,
        glyph_atlas,
        font_system,
        pass,
        request.outline,
        request.color[3],
    );
    emit_shadow_text_pass(
        batch,
        glyph_atlas,
        font_system,
        pass,
        request.shadow_color,
        request.shadow_offset,
    );
    let (_, colors) = sim_render::wow_markup::strip_markup_with_colors(
        request.marked_text,
        &glyph_atlas.item_quality_overrides,
    );
    let paint = TextPaint::inline(request.color, &colors);
    emit_glyph_paint(batch, glyph_atlas, font_system, pass, paint);
}

/// The text to shape, or `None` when the request draws nothing.
fn paintable_text<'a>(
    shape: &TextLayoutCacheRequest<'a>,
    pre_stripped: Option<&'a str>,
) -> Option<Cow<'a, str>> {
    if !can_emit_text(&shape) {
        return None;
    }
    Some(stripped_text(shape.text, pre_stripped)).filter(|text| !text.is_empty())
}

fn can_emit_text(shape: &TextLayoutCacheRequest<'_>) -> bool {
    !shape.text.is_empty()
        && shape.bounds.height > 0.0
        && line_height(shape.font_size, shape.rule).is_some()
}

fn stripped_text<'a>(text: &'a str, pre_stripped: Option<&'a str>) -> Cow<'a, str> {
    match pre_stripped {
        Some(stripped) => Cow::Borrowed(stripped),
        None => Cow::Owned(crate::render::strip_wow_markup(text)),
    }
}

pub(super) struct CachedTextLayout {
    pub(super) runs: Vec<CachedLayoutRun>,
    pub(super) total_height: f32,
}

pub struct TextLayoutCacheRequest<'a> {
    pub text: &'a str,
    pub font_path: Option<&'a str>,
    pub font_size: f32,
    pub bounds: Rectangle,
    pub word_wrap: bool,
    pub max_lines: u32,
    pub spacing: f32,
    pub rule: LineRule,
    /// Indented-wrap offset in the units of `bounds`, or zero.
    pub indent: f32,
}

impl<'a> TextLayoutCacheRequest<'a> {
    pub(super) fn shape(&self, (outline, shadow_offset): LetterLook) -> TextShapeRequest<'a> {
        let line = line_metrics(self.font_size, self.spacing, self.rule);
        TextShapeRequest {
            text: self.text,
            face: TextFace {
                path: self.font_path,
                size: self.font_size,
                outline,
                shadow_room: shadow_room(shadow_offset),
                rule: self.rule,
                window: WindowShape::STANDARD,
            },
            bounds_width: self.bounds.width,
            bounds_height: self.bounds.height,
            word_wrap: self.word_wrap,
            max_lines: self.max_lines,
            spacing: line.map_or(0.0, |line| line.spacing),
            indent: self.indent,
        }
    }
}

fn cached_text_layout(
    glyph_atlas: &mut GlyphAtlas,
    font_system: &mut WowFontSystem,
    (request, look): (TextLayoutCacheRequest<'_>, LetterLook),
) -> CachedTextLayout {
    let shape = request.shape(look);
    let key = shape_cache_hash(&shape);
    populate_text_layout_cache(glyph_atlas, font_system, key, shape);
    let entry = glyph_atlas
        .shape_cache
        .get_mut(&key)
        .expect("text cache entry");
    entry.last_used = glyph_atlas.shape_cache_generation;
    CachedTextLayout {
        runs: entry.runs.clone(),
        total_height: entry.total_height,
    }
}

fn populate_text_layout_cache(
    glyph_atlas: &mut GlyphAtlas,
    font_system: &mut WowFontSystem,
    key: u64,
    shape: TextShapeRequest<'_>,
) {
    let Entry::Vacant(entry) = glyph_atlas.shape_cache.entry(key) else {
        return;
    };
    let (max_lines, spacing, rule) = (shape.max_lines, shape.spacing, shape.face.rule);
    let (shaped, total_height) = shape_text_to_runs(font_system, shape);
    let runs = extract_layout_runs(
        font_system,
        &shaped.head,
        shaped.tail.as_ref(),
        max_lines,
        spacing,
        glyph_atlas.raster_scale,
        rule,
    );
    entry.insert(ShapeCacheEntry {
        runs,
        total_height,
        last_used: glyph_atlas.shape_cache_generation,
    });
}

pub(super) fn vertical_text_offset(
    justify_v: TextJustify,
    bounds_height: f32,
    total_height: f32,
) -> f32 {
    match justify_v {
        TextJustify::Left => 0.0, // TOP
        TextJustify::Center => (bounds_height - total_height) / 2.0,
        TextJustify::Right => bounds_height - total_height, // BOTTOM
    }
}

struct TextPassContext<'a> {
    runs: &'a [CachedLayoutRun],
    bounds: Rectangle,
    y_offset: f32,
    justify_h: TextJustify,
    glyph_tex_index: i32,
    alpha_gradient: Option<wow_ui_sim::widget::AlphaGradient>,
    grid: PixelGrid,
}

/// The screen pixels the quads of outlined text move down (answer 213). The
/// shadow and the outline passes are placed from the moved quads.
fn outline_drop(outline: wow_ui_sim::widget::TextOutline) -> f32 {
    match outline {
        wow_ui_sim::widget::TextOutline::None => 0.0,
        wow_ui_sim::widget::TextOutline::Outline => 1.0,
        wow_ui_sim::widget::TextOutline::ThickOutline => 2.0,
    }
}

fn emit_outline_text_pass(
    batch: &mut QuadBatch,
    glyph_atlas: &mut GlyphAtlas,
    font_system: &mut WowFontSystem,
    pass: &TextPassContext<'_>,
    outline: wow_ui_sim::widget::TextOutline,
    alpha: f32,
) {
    let outline_color = [0.0_f32, 0.0, 0.0, alpha];
    for offset in outline_rings(outline).iter().flat_map(|ring| ring.iter()) {
        emit_text_pass(
            batch,
            glyph_atlas,
            font_system,
            pass,
            outline_color,
            *offset,
        );
    }
}

/// The rings of black copies around the text. The thick outline has the inner
/// ring too: without it a thin stroke shows a gap before its outline.
fn outline_rings(outline: wow_ui_sim::widget::TextOutline) -> &'static [[(f32, f32); 8]] {
    match outline {
        wow_ui_sim::widget::TextOutline::None => &[],
        wow_ui_sim::widget::TextOutline::Outline => &OUTLINE_RINGS[..1],
        wow_ui_sim::widget::TextOutline::ThickOutline => &OUTLINE_RINGS,
    }
}

static OUTLINE_RINGS: [[(f32, f32); 8]; 2] = [OUTLINE_OFFSETS, THICK_OUTLINE_OFFSETS];

const OUTLINE_OFFSETS: [(f32, f32); 8] = [
    (-1.0, 0.0),
    (1.0, 0.0),
    (0.0, -1.0),
    (0.0, 1.0),
    (-1.0, -1.0),
    (1.0, -1.0),
    (-1.0, 1.0),
    (1.0, 1.0),
];

const THICK_OUTLINE_OFFSETS: [(f32, f32); 8] = [
    (-2.0, 0.0),
    (2.0, 0.0),
    (0.0, -2.0),
    (0.0, 2.0),
    (-2.0, -2.0),
    (2.0, -2.0),
    (-2.0, 2.0),
    (2.0, 2.0),
];

fn emit_shadow_text_pass(
    batch: &mut QuadBatch,
    glyph_atlas: &mut GlyphAtlas,
    font_system: &mut WowFontSystem,
    pass: &TextPassContext<'_>,
    shadow_color: Option<[f32; 4]>,
    shadow_offset: (f32, f32),
) {
    // Text with an alpha gradient has no visible shadow (answer 447).
    if shadow_offset == (0.0, 0.0) || pass.alpha_gradient.is_some() {
        return;
    }
    if let Some(color) = visible_shadow_color(shadow_color) {
        let offset = pass.grid.shadow_offset(shadow_offset);
        emit_text_pass(batch, glyph_atlas, font_system, pass, color, offset);
    }
}

fn visible_shadow_color(shadow_color: Option<[f32; 4]>) -> Option<[f32; 4]> {
    shadow_color.filter(|color| color[3] > 0.0)
}

fn emit_text_pass(
    batch: &mut QuadBatch,
    glyph_atlas: &mut GlyphAtlas,
    font_system: &mut WowFontSystem,
    pass: &TextPassContext<'_>,
    color: [f32; 4],
    offset: (f32, f32),
) {
    let paint = TextPaint {
        color,
        offset,
        inline_colors: &[],
    };
    emit_glyph_paint(batch, glyph_atlas, font_system, pass, paint);
}

struct TextPaint<'a> {
    color: [f32; 4],
    offset: (f32, f32),
    inline_colors: &'a [sim_render::wow_markup::InlineColorChange],
}

impl<'a> TextPaint<'a> {
    fn inline(color: [f32; 4], colors: &'a [sim_render::wow_markup::InlineColorChange]) -> Self {
        Self {
            color,
            offset: (0.0, 0.0),
            inline_colors: colors,
        }
    }
}

fn emit_glyph_paint(
    batch: &mut QuadBatch,
    glyph_atlas: &mut GlyphAtlas,
    font_system: &mut WowFontSystem,
    pass: &TextPassContext<'_>,
    paint: TextPaint<'_>,
) {
    let request = GlyphCacheEmitRequest {
        runs: pass.runs,
        bounds: pass.bounds,
        y_offset: pass.y_offset,
        justify_h: pass.justify_h,
        glyph_color: paint.color,
        inline_colors: paint.inline_colors,
        offset: paint.offset,
        glyph_tex_index: pass.glyph_tex_index,
        alpha_gradient: pass.alpha_gradient,
        grid: pass.grid,
    };
    emit_glyphs_from_cache(batch, glyph_atlas, font_system, request);
}
