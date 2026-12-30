//! Glyph atlas and text quad emission.
//!
//! Rasterizes text via cosmic-text, packs glyph bitmaps into a texture atlas,
//! and emits textured quads through the existing QuadBatch pipeline.
//!
//! Glyphs are stored as RGBA (white + alpha) so the shader's `tex * color`
//! multiplication produces correctly tinted text from vertex color.

use std::collections::HashMap;
use std::rc::Rc;
use std::sync::Arc;

use cosmic_text::{Buffer, CacheKey, SwashContent};
use iced::Rectangle;

use super::font::{LineRule, TextFace, WowFontSystem, line_height};
use super::indented_wrap::{
    IndentedTail, PlacedRun, drawn_line_count, placed_runs, second_line_start, shape_tail,
    wrap_limit,
};
use super::inline_layout::InlineBlock;
use super::inline_markup::WindowShape;
use super::letter_steps::ShapeLimits;
use super::shader::{BlendMode, QuadBatch};
use sim_render::font::spaced_text_height;
use wow_ui_sim::widget::TextJustify;

mod inline_emit;
mod line_cache;
mod pixel_grid;
mod span_rects;
mod text_emit;
pub use super::inline_layout::InlineTextRun;
pub use inline_emit::{InlineTextRequest, emit_inline_markup_quads, inline_markup_height};
pub use span_rects::{SpanRect, inline_text_span_rects, styled_text_span_rects};
pub use text_emit::{
    LetterLook, StyledTextRequest, TextLayoutCacheRequest, TextStyle, emit_colored_text_quads,
    emit_text_quads,
};
pub use text_emit::{
    PreparedBufferTextRequest, emit_prepared_buffer_text_quads, emit_styled_text_quads,
};

use pixel_grid::PixelGrid;

/// Size of the glyph atlas texture in pixels.
pub(crate) const GLYPH_ATLAS_SIZE: u32 = 2048;

/// A rasterized glyph in the atlas.
#[derive(Debug, Clone, Copy)]
struct GlyphEntry {
    /// UV rectangle in the atlas.
    uv_x: f32,
    uv_y: f32,
    uv_w: f32,
    uv_h: f32,
    /// Glyph bitmap dimensions in pixels.
    width: u32,
    height: u32,
    /// Swash placement offset from pen position to image left edge.
    left: i32,
    /// Swash placement offset from pen position to image top edge.
    top: i32,
}

/// Compute a u64 hash key for the shape cache from all inputs that affect glyph layout.
fn shape_cache_hash(shape: &TextShapeRequest<'_>) -> u64 {
    use std::hash::{Hash, Hasher};
    let mut h = std::hash::DefaultHasher::new();
    shape.text.hash(&mut h);
    shape.face.hash(&mut h);
    text_shape_width(shape).map(f32::to_bits).hash(&mut h);
    shape.bounds_height.to_bits().hash(&mut h);
    shape.max_lines.hash(&mut h);
    shape.spacing.to_bits().hash(&mut h);
    shape.indent.to_bits().hash(&mut h);
    h.finish()
}

/// A single glyph position extracted from a layout run.
#[derive(Clone)]
struct CachedGlyph {
    cache_key: CacheKey,
    x: i32,
    y: i32,
    scalar_position: usize,
    /// `scalar_position` without the line breaks before it.
    letter: i32,
    /// Edges of the glyph's advance from the left of its line, in layout units.
    left: f32,
    right: f32,
}

/// Extracted layout run data for cache replay.
#[derive(Clone)]
struct CachedLayoutRun {
    line_y: f32,
    /// Top of the line's box, in the coordinates of `line_y`.
    line_top: f32,
    line_w: f32,
    /// Indented-wrap offset of this line.
    indent: f32,
    glyphs: Vec<CachedGlyph>,
}

/// Cached shape result with LRU tracking.
struct ShapeCacheEntry {
    runs: Vec<CachedLayoutRun>,
    total_height: f32,
    last_used: u64,
}

/// Atlas for rasterized glyph bitmaps.
///
/// Packs glyphs left-to-right, top-to-bottom into a single RGBA texture.
/// Uses a simple row packer: each row has the height of the tallest glyph in it.
pub struct GlyphAtlas {
    /// Physical raster pixels per game layout unit, fixed for this atlas.
    raster_scale: f32,
    /// Screen pixels per layout unit that lines are rounded to.
    line_px_per_unit: f32,
    /// The window that text is drawn in.
    window: WindowShape,
    /// RGBA pixel data for the atlas texture.
    pixels: Vec<u8>,
    /// Current packing position.
    cursor_x: u32,
    cursor_y: u32,
    row_height: u32,
    /// Map from cosmic-text CacheKey to atlas entry.
    entries: HashMap<CacheKey, GlyphEntry>,
    /// Whether the atlas has new data since the last GPU upload.
    dirty: bool,
    /// Cache of shaped text layout runs keyed by u64 hash of shaping inputs.
    shape_cache: HashMap<u64, ShapeCacheEntry>,
    /// Line breaks of texts with inline icons, with the generation of last use.
    inline_cache: HashMap<u64, (Arc<InlineBlock>, u64)>,
    /// One-line FontString texts, with the generation of last use.
    line_cache: HashMap<u64, (Arc<crate::render::single_line::DrawnLine>, u64)>,
    /// Generation counter for LRU eviction.
    shape_cache_generation: u64,
    /// Unique path used to register this atlas in the GpuTextureAtlas.
    atlas_path: String,
    /// Override words that `|cnIQ<n>:` reads at glyph build.
    pub item_quality_overrides: sim_render::wow_markup::QualityOverrides,
}

impl std::fmt::Debug for GlyphAtlas {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("GlyphAtlas")
            .field("glyphs", &self.entries.len())
            .field("cursor", &(self.cursor_x, self.cursor_y))
            .finish()
    }
}

impl Default for GlyphAtlas {
    fn default() -> Self {
        Self::new()
    }
}

impl GlyphAtlas {
    pub fn new() -> Self {
        Self::with_raster_scale(1.0)
    }

    pub fn with_raster_scale(raster_scale: f32) -> Self {
        assert!(raster_scale.is_finite() && raster_scale > 0.0);
        Self {
            raster_scale,
            line_px_per_unit: raster_scale,
            window: WindowShape::STANDARD,
            pixels: vec![0u8; (GLYPH_ATLAS_SIZE * GLYPH_ATLAS_SIZE * 4) as usize],
            cursor_x: 0,
            cursor_y: 0,
            row_height: 0,
            entries: HashMap::new(),
            dirty: false,
            shape_cache: HashMap::new(),
            inline_cache: HashMap::new(),
            line_cache: HashMap::new(),
            shape_cache_generation: 0,
            atlas_path: "__glyph_atlas__".to_string(),
            item_quality_overrides: Default::default(),
        }
    }

    /// Screen pixels per unit of the layouts this atlas rasterizes.
    pub fn raster_scale(&self) -> f32 {
        self.raster_scale
    }

    /// Screen pixels per layout unit that lines are rounded to.
    pub fn line_px_per_unit(&self) -> f32 {
        self.line_px_per_unit
    }

    /// Take the screen pixels per layout unit and the window from `state`. The
    /// raster scale of this atlas can differ, as for a downscaled screenshot.
    pub fn follow_screen(&mut self, state: &wow_ui_sim::lua_api::SimState) {
        self.line_px_per_unit = state.px_per_unit();
        self.window = state.window_shape();
    }

    /// The window that text is drawn in, for the size of inline icons.
    pub fn window_shape(&self) -> WindowShape {
        self.window
    }

    /// The line rule of text that has no FontString of its own.
    pub fn pixel_rule(&self) -> LineRule {
        LineRule::Pixel {
            px_per_unit: self.line_px_per_unit,
        }
    }

    fn pixel_grid(&self, rule: LineRule) -> PixelGrid {
        PixelGrid::new(rule, self.raster_scale)
    }

    /// `bounds` with the left and right between which text of `rule` as wide as
    /// `bounds` is drawn, to clip it there.
    pub fn text_sides(
        &self,
        bounds: Rectangle,
        justify_h: TextJustify,
        rule: LineRule,
    ) -> Rectangle {
        self.pixel_grid(rule).sides(bounds, justify_h)
    }

    /// Where text of `rule` that continues a line at `x` starts.
    pub fn text_start(&self, x: f32, rule: LineRule) -> f32 {
        self.pixel_grid(rule).nearest(x)
    }

    /// The unique texture path used to identify this atlas in the GPU texture system.
    pub fn atlas_path(&self) -> &str {
        &self.atlas_path
    }

    /// Whether the atlas has new data that needs uploading.
    pub fn is_dirty(&self) -> bool {
        self.dirty
    }

    /// Mark as clean after GPU upload.
    pub fn mark_clean(&mut self) {
        self.dirty = false;
    }

    /// Advance the cache generation counter and sweep stale entries.
    ///
    /// Call once per frame. Sweeps entries unused for 120 generations (~2s)
    /// every 60 generations (~1s at 60fps).
    pub fn advance_generation(&mut self) {
        self.shape_cache_generation += 1;
        if self.shape_cache_generation.is_multiple_of(60) {
            let generation = self.shape_cache_generation;
            self.shape_cache
                .retain(|_, entry| generation - entry.last_used < 120);
            self.inline_cache
                .retain(|_, (_, last_used)| generation - *last_used < 120);
            self.line_cache
                .retain(|_, (_, last_used)| generation - *last_used < 120);
        }
    }

    /// Get the atlas pixel data and dimensions for GPU upload.
    pub fn texture_data(&self) -> (&[u8], u32, u32) {
        (&self.pixels, GLYPH_ATLAS_SIZE, GLYPH_ATLAS_SIZE)
    }

    /// Rasterize a glyph and add it to the atlas if not already present.
    fn ensure_glyph(
        &mut self,
        font_system: &mut WowFontSystem,
        cache_key: CacheKey,
    ) -> Option<GlyphEntry> {
        if let Some(entry) = self.entries.get(&cache_key) {
            return Some(*entry);
        }

        // Bound the raster em size before Swash allocates a bitmap.
        let raster_size = f32::from_bits(cache_key.font_size_bits);
        if !(raster_size > 0.0 && raster_size <= GLYPH_ATLAS_SIZE as f32) {
            return None;
        }

        let image = font_system
            .swash_cache
            .get_image(&mut font_system.font_system, cache_key)
            .as_ref()?;

        let width = image.placement.width;
        let height = image.placement.height;
        if width == 0 || height == 0 {
            return None;
        }

        let (atlas_x, atlas_y) = self.reserve_glyph_slot(width, height)?;
        let entry = self.insert_rasterized_glyph(cache_key, image, atlas_x, atlas_y);
        Some(entry)
    }

    fn insert_rasterized_glyph(
        &mut self,
        cache_key: CacheKey,
        image: &cosmic_text::SwashImage,
        atlas_x: u32,
        atlas_y: u32,
    ) -> GlyphEntry {
        let width = image.placement.width;
        let height = image.placement.height;
        write_glyph_pixels(
            &mut self.pixels,
            atlas_x,
            atlas_y,
            width,
            height,
            &image.data,
            image.content,
        );

        let entry = build_glyph_entry(
            atlas_x,
            atlas_y,
            width,
            height,
            image.placement.left,
            image.placement.top,
        );
        self.entries.insert(cache_key, entry);
        self.dirty = true;
        entry
    }

    fn reserve_glyph_slot(&mut self, width: u32, height: u32) -> Option<(u32, u32)> {
        if width > GLYPH_ATLAS_SIZE || height > GLYPH_ATLAS_SIZE {
            return None;
        }
        if self.cursor_x + width > GLYPH_ATLAS_SIZE {
            self.start_next_glyph_row();
        }

        if self.cursor_y + height > GLYPH_ATLAS_SIZE {
            tracing::warn!("Glyph atlas full ({} glyphs)", self.entries.len());
            return None;
        }

        let slot = (self.cursor_x, self.cursor_y);
        self.cursor_x += width + 1; // 1px padding
        self.row_height = self.row_height.max(height);
        Some(slot)
    }

    fn start_next_glyph_row(&mut self) {
        self.cursor_x = 0;
        self.cursor_y += self.row_height + 1; // 1px padding
        self.row_height = 0;
    }

    fn insert_shape_cache_entry(
        &mut self,
        key: u64,
        runs: Vec<CachedLayoutRun>,
        total_height: f32,
    ) {
        let generation = self.shape_cache_generation;
        self.shape_cache.insert(
            key,
            ShapeCacheEntry {
                runs,
                total_height,
                last_used: generation,
            },
        );
    }
}

fn build_glyph_entry(
    atlas_x: u32,
    atlas_y: u32,
    width: u32,
    height: u32,
    left: i32,
    top: i32,
) -> GlyphEntry {
    GlyphEntry {
        uv_x: atlas_x as f32 / GLYPH_ATLAS_SIZE as f32,
        uv_y: atlas_y as f32 / GLYPH_ATLAS_SIZE as f32,
        uv_w: width as f32 / GLYPH_ATLAS_SIZE as f32,
        uv_h: height as f32 / GLYPH_ATLAS_SIZE as f32,
        width,
        height,
        left,
        top,
    }
}

/// Write glyph pixels into the atlas at the given cursor position.
///
/// Handles all swash content types: Mask (alpha-only), Color (RGBA), SubpixelMask (RGB).
fn write_glyph_pixels(
    pixels: &mut [u8],
    cursor_x: u32,
    cursor_y: u32,
    width: u32,
    height: u32,
    data: &[u8],
    content: SwashContent,
) {
    match content {
        SwashContent::Mask => {
            write_mask_glyph_pixels(pixels, cursor_x, cursor_y, width, height, data)
        }
        SwashContent::Color => {
            write_color_glyph_pixels(pixels, cursor_x, cursor_y, width, height, data);
        }
        SwashContent::SubpixelMask => {
            write_subpixel_glyph_pixels(pixels, cursor_x, cursor_y, width, height, data);
        }
    }
}

fn write_mask_glyph_pixels(
    pixels: &mut [u8],
    cursor_x: u32,
    cursor_y: u32,
    width: u32,
    height: u32,
    data: &[u8],
) {
    for pixel in glyph_pixel_positions(cursor_x, cursor_y, width, height) {
        let alpha = data.get(pixel.src_idx).copied().unwrap_or(0);
        write_rgba_pixel(pixels, pixel.dst_idx, [255, 255, 255, alpha]);
    }
}

fn write_color_glyph_pixels(
    pixels: &mut [u8],
    cursor_x: u32,
    cursor_y: u32,
    width: u32,
    height: u32,
    data: &[u8],
) {
    for pixel in glyph_pixel_positions(cursor_x, cursor_y, width, height) {
        let src_idx = pixel.src_idx * 4;
        let rgba = [
            data.get(src_idx).copied().unwrap_or(0),
            data.get(src_idx + 1).copied().unwrap_or(0),
            data.get(src_idx + 2).copied().unwrap_or(0),
            data.get(src_idx + 3).copied().unwrap_or(0),
        ];
        write_rgba_pixel(pixels, pixel.dst_idx, rgba);
    }
}

fn write_subpixel_glyph_pixels(
    pixels: &mut [u8],
    cursor_x: u32,
    cursor_y: u32,
    width: u32,
    height: u32,
    data: &[u8],
) {
    for pixel in glyph_pixel_positions(cursor_x, cursor_y, width, height) {
        let src_idx = pixel.src_idx * 3;
        let r = data.get(src_idx).copied().unwrap_or(0);
        let g = data.get(src_idx + 1).copied().unwrap_or(0);
        let b = data.get(src_idx + 2).copied().unwrap_or(0);
        write_rgba_pixel(
            pixels,
            pixel.dst_idx,
            [255, 255, 255, subpixel_mask_alpha(r, g, b)],
        );
    }
}

struct GlyphPixelPosition {
    src_idx: usize,
    dst_idx: usize,
}

fn glyph_pixel_positions(
    cursor_x: u32,
    cursor_y: u32,
    width: u32,
    height: u32,
) -> impl Iterator<Item = GlyphPixelPosition> {
    (0..height).flat_map(move |y| {
        (0..width).map(move |x| GlyphPixelPosition {
            src_idx: (y * width + x) as usize,
            dst_idx: glyph_atlas_pixel_offset(cursor_x + x, cursor_y + y),
        })
    })
}

fn glyph_atlas_pixel_offset(x: u32, y: u32) -> usize {
    ((y * GLYPH_ATLAS_SIZE + x) * 4) as usize
}

fn write_rgba_pixel(pixels: &mut [u8], dst_idx: usize, rgba: [u8; 4]) {
    pixels[dst_idx..dst_idx + 4].copy_from_slice(&rgba);
}

fn subpixel_mask_alpha(r: u8, g: u8, b: u8) -> u8 {
    ((r as u16 + g as u16 + b as u16) / 3) as u8
}

/// A text shaped into cosmic-text buffers.
struct ShapedText {
    head: Rc<Buffer>,
    /// The lines after the first, when the text wraps indented.
    tail: Option<IndentedTail>,
}

/// Shape text into cosmic-text buffers and return total text height.
fn shape_text_to_runs(
    font_system: &mut WowFontSystem,
    shape: TextShapeRequest<'_>,
) -> (ShapedText, f32) {
    let line_height = line_height(shape.face.size, shape.face.rule)
        .expect("shape_text_to_runs requires a positive font size");
    let limits = ShapeLimits {
        height: Some(shape.bounds_height),
        ..ShapeLimits::wrapped(text_shape_width(&shape))
    };
    let buffer = font_system
        .shape_text((shape.text, None), &shape.face, limits)
        .expect("a font with a line height has a size");
    let tail = shape_tail(font_system, &buffer, shape.text, &shape.face, shape.indent);
    let total_height = shaped_text_total_height(
        &buffer,
        tail.as_ref(),
        shape.max_lines,
        line_height,
        shape.spacing,
    );
    (ShapedText { head: buffer, tail }, total_height)
}

fn text_shape_width(shape: &TextShapeRequest<'_>) -> Option<f32> {
    let wraps = shape.word_wrap && shape.bounds_width > 0.0;
    wraps.then(|| wrap_limit(shape.bounds_width, &shape.face))
}

fn shaped_text_total_height(
    head: &Buffer,
    tail: Option<&IndentedTail>,
    max_lines: u32,
    line_height: f32,
    spacing: f32,
) -> f32 {
    let mut runs = placed_runs(head, tail);
    runs.truncate(drawn_line_count(runs.len(), max_lines));
    spaced_text_height(text_total_height(&runs, line_height), runs.len(), spacing)
}

fn text_total_height(runs: &[PlacedRun<'_>], line_height: f32) -> f32 {
    if runs.len() <= 1 {
        return line_height;
    }

    let first_y = runs.first().map(|&(_, line_y, _)| line_y).unwrap_or(0.0);
    runs.last()
        .map(|&(_, line_y, _)| line_y - first_y + line_height)
        .unwrap_or(line_height)
}

struct TextShapeRequest<'a> {
    text: &'a str,
    face: TextFace<'a>,
    bounds_width: f32,
    bounds_height: f32,
    word_wrap: bool,
    max_lines: u32,
    spacing: f32,
    indent: f32,
}

/// Map cluster byte starts to scalar progress once per hard line, before wrapping.
fn scalar_positions_by_line(buffer: &Buffer) -> Vec<Vec<usize>> {
    buffer
        .lines
        .iter()
        .scan(0, |position, line| {
            let mut positions = vec![0; line.text().len() + 1];
            for (byte, _) in line.text().char_indices() {
                positions[byte] = *position;
                *position += 1;
            }
            positions[line.text().len()] = *position;
            *position += line.ending().as_str().chars().count();
            Some(positions)
        })
        .collect()
}

/// Extract glyph positions from layout runs into cacheable data.
fn extract_layout_runs(
    font_system: &mut WowFontSystem,
    head: &Buffer,
    tail: Option<&IndentedTail>,
    max_lines: u32,
    spacing: f32,
    raster_scale: f32,
    rule: LineRule,
) -> Vec<CachedLayoutRun> {
    let grid = PixelGrid::new(rule, raster_scale);
    let baseline = font_system.line_baseline(head, rule);
    let scalar_positions = ScalarPositions::new(head, tail);
    let mut runs = placed_runs(head, tail);
    runs.truncate(drawn_line_count(runs.len(), max_lines));
    runs.iter()
        .enumerate()
        .map(|(line_index, placed)| {
            let (run, line_y, indent) = placed;
            let spaced = line_index as f32 * spacing;
            let line_top = run.line_top + (line_y - run.line_y) + spaced;
            CachedLayoutRun {
                line_y: line_top + baseline.unwrap_or(run.line_y - run.line_top),
                line_top,
                line_w: run.line_w,
                indent: *indent,
                glyphs: cached_glyphs(&scalar_positions, placed, grid),
            }
        })
        .collect()
}

/// Scalar positions of the head and of the tail, both counted in the whole text.
struct ScalarPositions {
    head: Vec<Vec<usize>>,
    tail: Vec<Vec<usize>>,
    tail_start: usize,
    /// Line breaks of the text before the tail.
    tail_breaks: usize,
}

impl ScalarPositions {
    fn new(head: &Buffer, tail: Option<&IndentedTail>) -> Self {
        let head_positions = scalar_positions_by_line(head);
        let before_tail = tail
            .and_then(|_| second_line_start(head))
            .map_or_else(Vec::new, |start| characters_before(head, start));
        Self {
            head: head_positions,
            tail: tail.map_or_else(Vec::new, |tail| scalar_positions_by_line(&tail.buffer)),
            tail_start: before_tail.len(),
            tail_breaks: before_tail.iter().filter(|&&c| c == '\n').count(),
        }
    }

    fn get(&self, (run, _, indent): &PlacedRun<'_>, byte: usize) -> usize {
        if *indent > 0.0 {
            self.tail_start + self.tail[run.line_i][byte]
        } else {
            self.head[run.line_i][byte]
        }
    }

    fn breaks_before(&self, (run, _, indent): &PlacedRun<'_>) -> usize {
        if *indent > 0.0 {
            self.tail_breaks + run.line_i
        } else {
            run.line_i
        }
    }
}

/// Characters of the buffer's text before byte `end`, line breaks included.
fn characters_before(buffer: &Buffer, end: usize) -> Vec<char> {
    buffer
        .lines
        .iter()
        .flat_map(|line| {
            let ending = line.ending().as_str().chars();
            line.text().chars().chain(ending)
        })
        .scan(0, |byte, character| {
            let start = *byte;
            *byte += character.len_utf8();
            Some((start, character))
        })
        .take_while(|&(start, _)| start < end)
        .map(|(_, character)| character)
        .collect()
}

fn cached_glyphs(
    scalar_positions: &ScalarPositions,
    placed: &PlacedRun<'_>,
    grid: PixelGrid,
) -> Vec<CachedGlyph> {
    let (run, ..) = placed;
    let breaks = scalar_positions.breaks_before(placed);
    run.glyphs
        .iter()
        .map(|g| {
            let pg = grid.place_glyph(g);
            let scalar_position = scalar_positions.get(placed, g.start);
            CachedGlyph {
                cache_key: pg.cache_key,
                x: pg.x,
                y: pg.y,
                scalar_position,
                letter: (scalar_position - breaks) as i32,
                left: g.x,
                right: g.x + g.w,
            }
        })
        .collect()
}

pub(super) struct GlyphCacheEmitRequest<'a> {
    runs: &'a [CachedLayoutRun],
    bounds: Rectangle,
    y_offset: f32,
    justify_h: TextJustify,
    glyph_color: [f32; 4],
    inline_colors: &'a [sim_render::wow_markup::InlineColorChange],
    offset: (f32, f32),
    glyph_tex_index: i32,
    alpha_gradient: Option<wow_ui_sim::widget::AlphaGradient>,
    grid: PixelGrid,
}

/// Emit glyph quads from cached layout runs with a given color and offset.
fn emit_glyphs_from_cache(
    batch: &mut QuadBatch,
    glyph_atlas: &mut GlyphAtlas,
    font_system: &mut WowFontSystem,
    request: GlyphCacheEmitRequest<'_>,
) {
    for run in request.runs {
        let origin = line_origin(
            request.grid,
            request.bounds,
            request.y_offset,
            request.justify_h,
            run,
        );
        for glyph in &run.glyphs {
            emit_cached_glyph(
                batch,
                glyph_atlas,
                font_system,
                &request,
                run,
                origin,
                glyph,
            );
        }
    }
}

/// The point the glyphs and the box of one line are placed from: its left edge
/// and the top of the text block. Drawing and hit tests both read it.
fn line_origin(
    grid: PixelGrid,
    bounds: Rectangle,
    y_offset: f32,
    justify_h: TextJustify,
    run: &CachedLayoutRun,
) -> iced::Point {
    let (justify_h, indent) = if bounds.width <= 0.0 {
        (TextJustify::Left, 0.0)
    } else {
        (justify_h, run.indent)
    };
    iced::Point::new(
        grid.line_start(bounds, justify_h, run.line_w, indent),
        grid.block_top(bounds.y + y_offset),
    )
}

fn emit_cached_glyph(
    batch: &mut QuadBatch,
    glyph_atlas: &mut GlyphAtlas,
    font_system: &mut WowFontSystem,
    request: &GlyphCacheEmitRequest<'_>,
    run: &CachedLayoutRun,
    origin: iced::Point,
    glyph: &CachedGlyph,
) {
    let Some(entry) = glyph_atlas.ensure_glyph(font_system, glyph.cache_key) else {
        return;
    };

    let color = cached_glyph_color(request, glyph.scalar_position);
    batch.push_quad(
        cached_glyph_bounds(request, run, origin, glyph, entry),
        cached_glyph_uv(entry),
        color,
        request.glyph_tex_index,
        BlendMode::Alpha,
    );
    if let Some(gradient) = request.alpha_gradient {
        fade_last_quad(batch, gradient.edge_alphas(glyph.letter, color[3]));
    }
}

fn fade_last_quad(batch: &mut QuadBatch, [left, right]: [f32; 2]) {
    let first = batch.vertices.len() - 4;
    let corners = [left, right, right, left];
    for (vertex, alpha) in batch.vertices[first..].iter_mut().zip(corners) {
        vertex.color[3] = alpha;
    }
}

fn cached_glyph_color(request: &GlyphCacheEmitRequest<'_>, position: usize) -> [f32; 4] {
    let mut color = request.glyph_color;
    let end = request
        .inline_colors
        .partition_point(|change| change.scalar_position <= position);
    if let Some([r, g, b]) = request.inline_colors[..end]
        .last()
        .and_then(|change| change.rgb)
    {
        let scale = 1.0 / f32::from(u8::MAX);
        color = [
            f32::from(r) * scale,
            f32::from(g) * scale,
            f32::from(b) * scale,
            color[3],
        ];
    }
    color
}

fn cached_glyph_bounds(
    request: &GlyphCacheEmitRequest<'_>,
    run: &CachedLayoutRun,
    origin: iced::Point,
    glyph: &CachedGlyph,
    entry: GlyphEntry,
) -> Rectangle {
    let (grid, offset) = (request.grid, request.offset);
    let line = iced::Point::new(origin.x + offset.0, origin.y + run.line_y + offset.1);
    Rectangle::new(
        grid.glyph_corner(line, (glyph.x, glyph.y), (entry.left, entry.top)),
        iced::Size::new(
            grid.units(entry.width as f32),
            grid.units(entry.height as f32),
        ),
    )
}

fn cached_glyph_uv(entry: GlyphEntry) -> Rectangle {
    Rectangle::new(
        iced::Point::new(entry.uv_x, entry.uv_y),
        iced::Size::new(entry.uv_w, entry.uv_h),
    )
}

/// Measure the height of text after word-wrapping within the request's width;
/// its height and line limit are not applied.
///
/// Returns the total pixel height the text would occupy when rendered with
/// the specified font, size, and wrapping constraints. Uses the shape cache
/// to avoid re-shaping text that has already been measured.
pub fn measure_text_height(
    font_system: &mut WowFontSystem,
    glyph_atlas: &mut GlyphAtlas,
    (request, look): (TextLayoutCacheRequest<'_>, LetterLook),
) -> f32 {
    let stripped = crate::render::strip_wow_markup(request.text);
    if stripped.is_empty() {
        return 0.0;
    }
    let shape = TextShapeRequest {
        text: &stripped,
        bounds_height: 10000.0,
        max_lines: 0,
        ..request.shape(look)
    };
    let key = shape_cache_hash(&shape);
    if let Some(entry) = glyph_atlas.shape_cache.get_mut(&key) {
        entry.last_used = glyph_atlas.shape_cache_generation;
        return entry.total_height;
    }
    let (spacing, rule) = (shape.spacing, shape.face.rule);
    let (shaped, total_height) = shape_text_to_runs(font_system, shape);
    let scale = glyph_atlas.raster_scale;
    let tail = shaped.tail.as_ref();
    let runs = extract_layout_runs(font_system, &shaped.head, tail, 0, spacing, scale, rule);
    glyph_atlas.insert_shape_cache_entry(key, runs, total_height);
    total_height
}

#[cfg(test)]
mod tests;
