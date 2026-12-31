//! Text with inline texture and atlas escapes (`|T...|t`, `|A...|a`).
//!
//! The client draws these escapes as images in the line and makes room for
//! them, so text after an icon moves right by the icon's width. Text runs and
//! icons are laid out here piece by piece: text pieces are shaped and drawn by
//! [`emit_colored_text_quads`], icons become textured quads centered on their
//! line.

use crate::render::inline_markup::{
    InlineIcon, InlineIconSource, WindowShape, snap_icon_right_edge,
};
use iced::{Point, Rectangle, Size};
use sim_render::wow_markup::QualityOverrides;
use std::hash::{Hash, Hasher};
use std::sync::Arc;

use super::text_emit::{StyledTextRequest, TextLayoutCacheRequest, emit_colored_text_quads};
use super::{GlyphAtlas, PixelGrid};
use crate::render::font::{LineRule, TextFace, WowFontSystem, line_metrics, shadow_room};
use crate::render::indented_wrap::line_x;
use crate::render::inline_layout::{
    InlineBlock, InlineItem, InlineLayoutSpec, InlineLine, InlineText, InlineTextRun, PlacedItem,
    lay_out_block,
};
use crate::render::shader::{BlendMode, QuadBatch};
use wow_ui_sim::widget::TextJustify;

/// Everything [`emit_inline_markup_quads`] needs besides the runs.
pub struct InlineTextRequest<'a> {
    pub runs: &'a [InlineTextRun<'a>],
    pub bounds: Rectangle,
    pub font_path: Option<&'a str>,
    /// Font size in screen pixels.
    pub font_size: f32,
    /// Screen pixels per UI unit, for the icon offsets the escapes give in UI
    /// units. Icon sizes follow `font_size` and `window`.
    pub icon_scale: f32,
    pub window: WindowShape,
    pub justify_h: TextJustify,
    pub justify_v: TextJustify,
    pub word_wrap: bool,
    pub max_lines: u32,
    pub spacing: f32,
    pub rule: LineRule,
    pub glyph_tex_index: i32,
    pub shadow_color: Option<[f32; 4]>,
    /// The numbers of `SetShadowOffset`, y pointing up.
    pub shadow_offset: (f32, f32),
    pub outline: wow_ui_sim::widget::TextOutline,
    /// Alpha the icons are drawn with.
    pub alpha: f32,
    /// Indented-wrap offset in the units of `bounds`, or zero.
    pub indent: f32,
}

impl InlineTextRequest<'_> {
    pub(crate) fn layout_spec(&self) -> InlineLayoutSpec<'_> {
        InlineLayoutSpec {
            runs: self.runs,
            face: TextFace {
                path: self.font_path,
                size: self.font_size,
                outline: self.outline,
                shadow_room: shadow_room(self.shadow_offset),
                rule: self.rule,
                window: self.window,
            },
            wrap_width: self.bounds.width,
            breaks: if self.word_wrap {
                cosmic_text::Wrap::WordOrGlyph
            } else {
                cosmic_text::Wrap::None
            },
            max_lines: self.max_lines,
            indent: self.indent,
        }
    }

    /// The space between two lines as the rule rounds it.
    pub(crate) fn line_spacing(&self) -> f32 {
        line_metrics(self.font_size, self.spacing, self.rule).map_or(0.0, |line| line.spacing)
    }
}

/// Lay the runs out in lines and emit their glyph and icon quads.
///
/// R88e.6 verifies taller-icon line-height growth. R88f.L.2 verifies that
/// FontString drawing snaps each icon's absolute right edge and advances later text
/// from that cursor. Tooltip use remains UNKNOWN and does not enable the snap.
pub fn emit_inline_markup_quads(
    batch: &mut QuadBatch,
    font_system: &mut WowFontSystem,
    glyph_atlas: &mut GlyphAtlas,
    request: &InlineTextRequest<'_>,
    snap_icon_edge: bool,
) {
    let Some(block) = glyph_atlas.inline_block(font_system, &request.layout_spec()) else {
        return;
    };
    let grid = glyph_atlas.pixel_grid(request.rule);
    let mut target = InlineTarget {
        batch,
        font_system,
        glyph_atlas,
    };
    for (line, line_box) in line_boxes(request, &block, grid) {
        emit_inline_line(&mut target, request, line, &line_box, snap_icon_edge);
    }
}

/// What the items of a line are painted into.
struct InlineTarget<'a> {
    batch: &'a mut QuadBatch,
    font_system: &'a mut WowFontSystem,
    glyph_atlas: &'a mut GlyphAtlas,
}

fn emit_inline_line(
    target: &mut InlineTarget<'_>,
    request: &InlineTextRequest<'_>,
    line: &InlineLine,
    line_box: &LineBox,
    snap_icon_edge: bool,
) {
    let grid = target.glyph_atlas.pixel_grid(request.rule);
    for (item_x, placed) in item_positions(line, line_box.x, snap_icon_edge, grid) {
        emit_inline_item(target, request, line_box, placed, item_x);
    }
}

/// Each item of a line with the x it is drawn at. Text continues the line on
/// the nearest pixel.
pub(super) fn item_positions(
    line: &InlineLine,
    start: f32,
    snap_icon_edge: bool,
    grid: PixelGrid,
) -> impl Iterator<Item = (f32, &PlacedItem)> {
    line.items.iter().scan(start, move |cursor, placed| {
        let x = if snap_icon_edge {
            *cursor
        } else {
            start + placed.x
        };
        let (drawn_x, end) = match placed.item {
            InlineItem::Text(_) => (grid.nearest(x), x + placed.width),
            InlineItem::Icon(_) => (x, snap_icon_right_edge(x, placed.width)),
        };
        *cursor = end;
        Some((drawn_x, placed))
    })
}

/// Each line of a block with the box it is drawn in.
pub(super) fn line_boxes<'a>(
    request: &'a InlineTextRequest<'a>,
    block: &'a InlineBlock,
    grid: PixelGrid,
) -> impl Iterator<Item = (&'a InlineLine, LineBox)> {
    let top = grid.block_top(block_top(
        request,
        block.total_height(request.line_spacing()),
    ));
    let lines = block.lines.iter().zip(&block.heights).enumerate();
    lines.scan(top, move |y, (index, (line, &height))| {
        let line_box = LineBox {
            x: line_start_x(request, index, line.width, grid),
            y: *y,
            height,
            text_height: block.line_height,
        };
        *y += height + request.line_spacing();
        Some((line, line_box))
    })
}

/// Paint one item at `item_x`.
fn emit_inline_item(
    target: &mut InlineTarget<'_>,
    request: &InlineTextRequest<'_>,
    line_box: &LineBox,
    placed: &PlacedItem,
    item_x: f32,
) {
    match &placed.item {
        InlineItem::Text(text) => {
            emit_text_piece(
                target.batch,
                target.font_system,
                target.glyph_atlas,
                request,
                text,
                line_box.text_bounds(item_x, placed.width),
            );
        }
        InlineItem::Icon(icon) => {
            let bounds = line_box.icon_bounds(item_x, placed, icon, request.icon_scale);
            push_inline_icon(target.batch, icon, bounds, request.alpha);
        }
    }
}

fn block_top(request: &InlineTextRequest<'_>, total_height: f32) -> f32 {
    request.bounds.y
        + match request.justify_v {
            TextJustify::Left => 0.0,
            TextJustify::Center => (request.bounds.height - total_height) / 2.0,
            TextJustify::Right => request.bounds.height - total_height,
        }
}

/// Height the lines of `request` take, as [`emit_inline_markup_quads`] draws
/// them.
pub fn inline_markup_height(
    font_system: &mut WowFontSystem,
    glyph_atlas: &GlyphAtlas,
    request: &InlineTextRequest<'_>,
) -> f32 {
    let overrides = glyph_atlas.item_quality_overrides;
    lay_out_block(font_system, &overrides, &request.layout_spec())
        .map_or(0.0, |block| block.total_height(request.line_spacing()))
}

impl GlyphAtlas {
    /// The lines of `spec`, laid out once while it stays in use.
    pub(super) fn inline_block(
        &mut self,
        font_system: &mut WowFontSystem,
        spec: &InlineLayoutSpec<'_>,
    ) -> Option<Arc<InlineBlock>> {
        let key = inline_cache_key(spec, &self.item_quality_overrides);
        let generation = self.shape_cache_generation;
        if let Some((block, last_used)) = self.inline_cache.get_mut(&key) {
            *last_used = generation;
            return Some(Arc::clone(block));
        }
        let block = lay_out_block(font_system, &self.item_quality_overrides, spec)?;
        let block = Arc::new(block);
        self.inline_cache
            .insert(key, (Arc::clone(&block), generation));
        Some(block)
    }
}

fn inline_cache_key(spec: &InlineLayoutSpec<'_>, overrides: &QualityOverrides) -> u64 {
    let mut hasher = std::hash::DefaultHasher::new();
    for run in spec.runs {
        (run.text, run.color.map(f32::to_bits)).hash(&mut hasher);
    }
    overrides.hash(&mut hasher);
    spec.face.hash(&mut hasher);
    let sizes = [spec.wrap_width, spec.indent];
    sizes.map(f32::to_bits).hash(&mut hasher);
    (std::mem::discriminant(&spec.breaks), spec.max_lines).hash(&mut hasher);
    hasher.finish()
}

/// Where one line is drawn: its left edge, top and height, and the height of
/// its text.
pub(super) struct LineBox {
    pub(super) x: f32,
    pub(super) y: f32,
    pub(super) height: f32,
    text_height: f32,
}

impl LineBox {
    pub(super) fn text_bounds(&self, x: f32, width: f32) -> Rectangle {
        Rectangle::new(
            Point::new(x, self.y + (self.height - self.text_height) / 2.0),
            Size::new(width.max(1.0), self.text_height),
        )
    }

    /// INFERRED simulator placement: mode 1 centers on the caller metric, but
    /// the native default mode and the 0/1/2 mapping are UNKNOWN.
    fn icon_bounds(&self, x: f32, placed: &PlacedItem, icon: &InlineIcon, scale: f32) -> Rectangle {
        Rectangle::new(
            Point::new(
                x + icon.offset_x * scale,
                self.y + (self.height - placed.height) / 2.0 - icon.offset_y * scale,
            ),
            Size::new(placed.width, placed.height),
        )
    }
}

/// A line wider than the bounds starts at their left.
fn line_start_x(
    request: &InlineTextRequest<'_>,
    index: usize,
    line_width: f32,
    grid: PixelGrid,
) -> f32 {
    let indent = request.layout_spec().line_indent(index);
    let (anchor, offset) = line_x(request.justify_h, request.bounds.width, line_width, indent);
    let (justify_h, indent) = if anchor + offset < 0.0 {
        (TextJustify::Left, 0.0)
    } else {
        (request.justify_h, indent)
    };
    grid.line_start(request.bounds, justify_h, line_width, indent)
}

fn emit_text_piece(
    batch: &mut QuadBatch,
    font_system: &mut WowFontSystem,
    glyph_atlas: &mut GlyphAtlas,
    request: &InlineTextRequest<'_>,
    span: &InlineText,
    bounds: Rectangle,
) {
    emit_colored_text_quads(
        batch,
        font_system,
        glyph_atlas,
        text_piece_request(request, span, bounds),
        request.glyph_tex_index,
        &span.colors,
    );
}

/// The text of one piece as drawing and hit tests lay it out.
pub(super) fn text_piece_request<'a>(
    request: &InlineTextRequest<'a>,
    span: &'a InlineText,
    bounds: Rectangle,
) -> StyledTextRequest<'a> {
    StyledTextRequest {
        shape: TextLayoutCacheRequest {
            text: &span.text,
            bounds,
            font_path: request.font_path,
            font_size: request.font_size,
            word_wrap: false,
            max_lines: 0,
            spacing: 0.0,
            rule: request.rule,
            indent: 0.0,
        },
        style: inline_text_style(request, span.color),
        pre_stripped: Some(&span.text),
    }
}

fn inline_text_style(
    request: &InlineTextRequest<'_>,
    color: [f32; 4],
) -> crate::render::glyph::TextStyle {
    crate::render::glyph::TextStyle {
        color,
        justify_h: TextJustify::Left,
        justify_v: TextJustify::Center,
        shadow: request.shadow_color,
        shadow_offset: request.shadow_offset,
        outline: request.outline,
        alpha_gradient: None,
    }
}

/// Push the icon's textured quad. Its texture loads like any other texture
/// path; unknown atlas and file IDs draw no quad in this simulator, while
/// their native result remains UNKNOWN (R88d). R88f.L.2 verifies that the
/// FontString path snaps the absolute right edge while keeping this quad's width unchanged.
pub(crate) fn push_inline_icon(
    batch: &mut QuadBatch,
    icon: &InlineIcon,
    bounds: Rectangle,
    alpha: f32,
) {
    let [r, g, b] = icon.vertex_color.unwrap_or([1.0, 1.0, 1.0]);
    let tint = [r, g, b, alpha];
    match &icon.source {
        InlineIconSource::File(path) => push_file_icon(batch, path, icon.tex_coords, bounds, tint),
        InlineIconSource::FileId(id) => {
            if let Some(path) = wow_ui_sim::manifest_interface_data::get_texture_path(*id) {
                let path = format!("Interface\\{}", path.replace('/', "\\"));
                push_file_icon(batch, &path, icon.tex_coords, bounds, tint);
            }
        }
        InlineIconSource::Atlas(name) => {
            if let Some(lookup) = wow_ui_sim::atlas::get_render_atlas_info(name) {
                let info = lookup.info;
                // The atlas region gets a texture of its own, as for an atlas
                // set on a Texture, so filtering cannot bleed in its neighbours.
                let path = format!(
                    "{}@crop:{:.6},{:.6},{:.6},{:.6}",
                    info.file,
                    info.left_tex_coord,
                    info.right_tex_coord,
                    info.top_tex_coord,
                    info.bottom_tex_coord
                );
                batch.push_textured_path(bounds, &path, tint, BlendMode::Alpha);
            }
        }
    }
}

fn push_file_icon(
    batch: &mut QuadBatch,
    path: &str,
    tex_coords: Option<(f32, f32, f32, f32)>,
    bounds: Rectangle,
    tint: [f32; 4],
) {
    match tex_coords {
        Some((left, right, top, bottom)) => {
            let uvs = Rectangle::new(Point::new(left, top), Size::new(right - left, bottom - top));
            batch.push_textured_path_uv(bounds, uvs, path, tint, BlendMode::Alpha);
        }
        None => batch.push_textured_path(bounds, path, tint, BlendMode::Alpha),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::render::inline_layout::{layout_inline_runs, line_box_heights};
    use crate::render::inline_markup::{InlinePiece, split_inline_markup};

    fn request<'a>(
        runs: &'a [InlineTextRun<'a>],
        width: f32,
        word_wrap: bool,
    ) -> InlineTextRequest<'a> {
        InlineTextRequest {
            runs,
            bounds: Rectangle::new(Point::ORIGIN, Size::new(width, 100.0)),
            font_path: None,
            font_size: 24.0,
            icon_scale: 2.0,
            window: WindowShape::STANDARD,
            justify_h: TextJustify::Left,
            justify_v: TextJustify::Left,
            word_wrap,
            max_lines: 0,
            spacing: 0.0,
            rule: SMOOTH,
            glyph_tex_index: 0,
            shadow_color: None,
            shadow_offset: (0.0, 0.0),
            outline: wow_ui_sim::widget::TextOutline::None,
            alpha: 1.0,
            indent: 0.0,
        }
    }

    /// Nothing but the steps of the letters follows whole pixels.
    const SMOOTH: LineRule = LineRule::Smooth {
        px_per_unit: 1.0,
        face_ratio: 1.0,
        drawn: true,
    };
    const GLYPHS: i32 = 7;
    const WHITE: [f32; 4] = [1.0; 4];
    const GREEN: [f32; 4] = [0.0, 1.0, 0.0, 1.0];

    fn vertex_colors(batch: &QuadBatch) -> Vec<[u8; 4]> {
        batch
            .vertices
            .chunks(4)
            .filter(|quad| quad[0].tex_index == GLYPHS)
            .map(|quad| quad[0].color.map(|part| (part * 255.0).round() as u8))
            .collect()
    }

    /// The color of each glyph the runs draw, in reading order. A space draws
    /// no glyph.
    fn drawn_colors(runs: &[InlineTextRun<'_>], width: f32, word_wrap: bool) -> Vec<[u8; 4]> {
        let request = InlineTextRequest {
            glyph_tex_index: GLYPHS,
            ..request(runs, width, word_wrap)
        };
        let mut batch = QuadBatch::new();
        let mut fonts = WowFontSystem::new();
        let mut glyphs = GlyphAtlas::new();
        emit_inline_markup_quads(&mut batch, &mut fonts, &mut glyphs, &request, false);
        vertex_colors(&batch)
    }

    /// [`drawn_colors`] as one letter per glyph: White, Red or Green.
    fn letters(text: &str, color: [f32; 4], width: f32, word_wrap: bool) -> String {
        drawn_colors(&[InlineTextRun { text, color }], width, word_wrap)
            .into_iter()
            .map(|color| match color {
                [255, 255, 255, 255] => 'W',
                [255, 0, 0, 255] => 'R',
                [0, 255, 0, 255] => 'G',
                other => panic!("unexpected glyph color {other:?}"),
            })
            .collect()
    }

    #[test]
    fn a_color_applies_before_across_and_after_an_icon() {
        let text = "|cff00ff00AB|r|T1:16|t|cffff0000CD|A:x:16:16|aEF|r|T1:16|tGH";
        assert_eq!(letters(text, WHITE, 500.0, false), "GGRRRRWW");
        let text = "AB|T1:16|t|cffff0000CD";
        assert_eq!(letters(text, WHITE, 500.0, false), "WWRR");
    }

    /// VERIFIED (clean room answer 334, item 4): the alpha of the text replaces AA.
    #[test]
    fn the_alpha_of_a_color_escape_has_no_effect() {
        assert_eq!(letters("|c00ff0000AB|rC", WHITE, 500.0, false), "RRW");
        let half = [1.0, 1.0, 1.0, 0.5];
        for text in ["|c00ff0000A|rB", "|cffff0000A|r|T1:16|tB"] {
            let colors = drawn_colors(&[InlineTextRun { text, color: half }], 500.0, false);
            assert_eq!(colors, [[255, 0, 0, 128], [255, 255, 255, 128]], "{text}");
        }
        assert_eq!(styled_colors("|c00ff0000A"), [[255, 0, 0, 255]]);
    }

    #[test]
    fn nested_colors_close_one_at_a_time_across_icons() {
        let text = "|cffff0000A|cff00ff00B|T1:16|tC|rD|T1:16|t|rE";
        assert_eq!(letters(text, WHITE, 500.0, false), "RGGRW");
        // After the last `|r` a run has its own color again.
        let text = "|cffff0000A|T1:16|tB|rC";
        assert_eq!(letters(text, GREEN, 500.0, false), "RRG");
    }

    #[test]
    fn wrapped_and_broken_lines_keep_their_colors() {
        let text = "|cffff0000AB CD EF|r GH|T1:16|t IJ";
        let runs = [InlineTextRun { text, color: WHITE }];
        let lines = layout_inline_runs(
            &request(&runs, 20.0, true).layout_spec(),
            &Default::default(),
            measure,
        );
        assert!(lines.len() > 2);
        assert_eq!(letters(text, WHITE, 20.0, true), "RRRRRRWWWW");
        let text = "|cffff0000AB|nCD\nE|rF|T1:16|tGH";
        assert_eq!(letters(text, WHITE, 500.0, false), "RRRRRWWW");
    }

    /// Color names are read by the same reader as in text without an icon.
    #[test]
    fn named_colors_paint_as_in_text_without_an_icon() {
        let text = "A|cnRED_FONT_COLOR:BC|T1:16|tDE|rF";
        let with_icon = drawn_colors(&[InlineTextRun { text, color: WHITE }], 500.0, false);
        assert_eq!(with_icon, styled_colors("A|cnRED_FONT_COLOR:BCDE|rF"));
        // Wrath has no color rows: the name paints nothing there.
        let red = !cfg!(feature = "client-wrath");
        let named: Vec<bool> = with_icon.iter().map(|color| *color != [255; 4]).collect();
        assert_eq!(named, [false, red, red, red, red, false]);
    }

    #[test]
    fn a_quality_override_colors_icon_text() {
        let text = "|cnIQ3:A|T1:16|tB|r";
        let runs = [InlineTextRun { text, color: WHITE }];
        let request = InlineTextRequest {
            glyph_tex_index: GLYPHS,
            ..request(&runs, 500.0, false)
        };
        let mut batch = QuadBatch::new();
        let mut fonts = WowFontSystem::new();
        let mut glyphs = GlyphAtlas::new();
        glyphs.item_quality_overrides[3] = Some(0xff00_ff00);
        emit_inline_markup_quads(&mut batch, &mut fonts, &mut glyphs, &request, false);
        let green = [0, 255, 0, 255];
        let expected = if cfg!(feature = "client-wrath") {
            [[255; 4]; 2]
        } else {
            [green; 2]
        };
        assert_eq!(vertex_colors(&batch), expected);
    }

    /// The glyph colors of the same text in a FontString without icons.
    fn styled_colors(text: &str) -> Vec<[u8; 4]> {
        let mut batch = QuadBatch::new();
        let mut fonts = WowFontSystem::new();
        let mut glyphs = GlyphAtlas::new();
        let request = styled_request(text);
        crate::render::glyph::emit_styled_text_quads(&mut batch, &mut fonts, &mut glyphs, request);
        for vertex in &mut batch.vertices {
            vertex.tex_index = GLYPHS;
        }
        vertex_colors(&batch)
    }

    fn styled_request(text: &str) -> crate::render::glyph::StyledTextRequest<'_> {
        let runs = &[];
        let base = request(runs, 500.0, false);
        crate::render::glyph::StyledTextRequest {
            shape: crate::render::glyph::TextLayoutCacheRequest {
                text,
                bounds: base.bounds,
                font_path: None,
                font_size: base.font_size,
                word_wrap: false,
                max_lines: 0,
                spacing: 0.0,
                rule: SMOOTH,
                indent: 0.0,
            },
            style: inline_text_style(&base, WHITE),
            pre_stripped: None,
        }
    }

    /// Five pixels per character.
    fn measure((text, _): (&str, Option<char>)) -> f32 {
        text.chars().count() as f32 * 5.0
    }

    fn assert_near(actual: f32, expected: f32) {
        assert!((actual - expected).abs() < 0.01, "{actual}, {expected}");
    }

    /// Label, position and width of each item, to a hundredth of a pixel.
    fn summary(lines: &[InlineLine]) -> Vec<Vec<(String, f32, f32)>> {
        lines
            .iter()
            .map(|line| {
                line.items
                    .iter()
                    .map(|placed| {
                        let label = match &placed.item {
                            InlineItem::Text(span) => span.text.clone(),
                            InlineItem::Icon(_) => "<icon>".to_string(),
                        };
                        let hundredths = |value: f32| (value * 100.0).round() / 100.0;
                        (label, hundredths(placed.x), hundredths(placed.width))
                    })
                    .collect()
            })
            .collect()
    }

    // R88e.6 verifies width participation; the sizes follow answer 417.
    #[test]
    fn icons_take_room_in_the_line() {
        let runs = [InlineTextRun {
            text: "|A:hud-backpack:14:14|a 3 |A:banker:0:0|a 2",
            color: [1.0; 4],
        }];
        let lines = layout_inline_runs(
            &request(&runs, 500.0, false).layout_spec(),
            &Default::default(),
            measure,
        );
        // 14 * 24 / (14 * 0.8) = 30 px; size 0 is the 24 px line of the
        // 24 px font.
        assert_eq!(
            summary(&lines),
            vec![vec![
                ("<icon>".into(), 0.0, 30.0),
                (" 3 ".into(), 30.0, 15.0),
                ("<icon>".into(), 45.0, 24.0),
                (" 2".into(), 69.0, 10.0),
            ]]
        );
        assert_near(lines[0].width, 79.0);
        let InlineItem::Icon(_) = &lines[0].items[0].item else {
            panic!("icon first");
        };
        assert_near(lines[0].items[0].height, 30.0);
    }

    /// Five pixels per character and an icon of 5 * 24 / 11.2 = 10.71, in 31 pixels: the space at a break and the one past
    /// the end of the region take no room when drawn (answer 291). The measured width
    /// has them (answer 471).
    #[test]
    fn a_line_with_an_icon_ends_before_the_space_at_its_break() {
        for (text, widths) in [
            ("|T133784:5|t ab cd", vec![(25.71, 30.71), (10.0, 10.0)]),
            ("|T133784:5|t abc ", vec![(30.71, 35.71)]),
            ("|T133784:5|t a ", vec![(25.71, 25.71)]),
        ] {
            let runs = [InlineTextRun {
                text,
                color: [1.0; 4],
            }];
            let spec = request(&runs, 31.0, true);
            let lines = layout_inline_runs(&spec.layout_spec(), &Default::default(), measure);
            let hundredths = |value: f32| (value * 100.0).round() / 100.0;
            let found: Vec<(f32, f32)> = lines
                .iter()
                .map(|line| (hundredths(line.width), hundredths(line.measured)))
                .collect();
            assert_eq!(found, widths, "{text}");
        }
    }

    // R88e.6 verifies line-height growth. 32 * 24 / 11.2 = 68.57 px.
    #[test]
    fn a_tall_icon_raises_its_line() {
        let runs = [InlineTextRun {
            text: "a|T133784:32|t|nb",
            color: [1.0; 4],
        }];
        let lines = layout_inline_runs(
            &request(&runs, 500.0, false).layout_spec(),
            &Default::default(),
            measure,
        );
        let heights = line_box_heights(&lines, 29.0);
        assert_near(heights[0], 68.571);
        assert_eq!(heights[1..], [29.0]);
    }

    // R88e.6 verifies accepted icon width enters the wrap check.
    #[test]
    fn word_wrap_moves_an_icon_to_the_next_line() {
        let runs = [InlineTextRun {
            text: "abcd |T133784:10|t",
            color: [1.0; 4],
        }];
        let lines = layout_inline_runs(
            &request(&runs, 30.0, true).layout_spec(),
            &Default::default(),
            measure,
        );
        assert_eq!(
            summary(&lines),
            vec![
                vec![("abcd ".into(), 0.0, 25.0)],
                vec![("<icon>".into(), 0.0, 21.43)]
            ]
        );
    }

    /// A word wider than a whole line starts on its own line and breaks between its letters
    /// (answers 203 and 471).
    #[test]
    fn a_wide_word_beside_an_icon_breaks_between_its_letters() {
        let text = "a |T133784:5|tabcdefgh ij";
        let runs = [InlineTextRun { text, color: WHITE }];
        let spec = request(&runs, 30.0, true);
        let lines = layout_inline_runs(&spec.layout_spec(), &Default::default(), measure);
        let shown: Vec<String> = summary(&lines)
            .iter()
            .map(|line| line.iter().map(|(label, ..)| label.as_str()).collect())
            .collect();
        assert_eq!(shown, ["a <icon>", "abcdef", "gh ij"]);
        let text = "|cffff0000abcdefgh|r|T133784:5|t";
        assert_eq!(letters(text, WHITE, 30.0, true), "RRRRRRRR");
    }

    #[test]
    fn a_word_with_two_run_colors_does_not_break_at_the_color() {
        let runs = [
            InlineTextRun {
                text: "|A:x:5:5|a |cffff0000ab|rc",
                color: WHITE,
            },
            InlineTextRun {
                text: "d|cffff0000e|rf",
                color: GREEN,
            },
        ];
        // The icon, the space and "abc" fit in the width; the whole word does not.
        let spec = request(&runs, 32.0, true);
        let lines = layout_inline_runs(&spec.layout_spec(), &Default::default(), measure);
        let shown: Vec<String> = summary(&lines)
            .iter()
            .map(|line| line.iter().map(|(label, ..)| label.as_str()).collect())
            .collect();
        assert_eq!(shown, ["<icon> ", "abcdef"]);
        let green = [0, 255, 0, 255];
        let red = [255, 0, 0, 255];
        assert_eq!(
            drawn_colors(&runs, 500.0, true),
            [red, red, [255; 4], green, red, green]
        );
    }

    #[test]
    fn line_breaks_and_colored_runs_keep_their_order() {
        let runs = [
            InlineTextRun {
                text: "a|A:x:5:5|a",
                color: [1.0, 0.0, 0.0, 1.0],
            },
            InlineTextRun {
                text: "b\nc",
                color: [0.0, 1.0, 0.0, 1.0],
            },
        ];
        let lines = layout_inline_runs(
            &request(&runs, 500.0, false).layout_spec(),
            &Default::default(),
            measure,
        );
        assert_eq!(
            summary(&lines),
            vec![
                vec![
                    ("a".into(), 0.0, 5.0),
                    ("<icon>".into(), 5.0, 10.71),
                    ("b".into(), 15.71, 5.0)
                ],
                vec![("c".into(), 0.0, 5.0)],
            ]
        );
    }

    #[test]
    fn atlas_icon_uses_its_own_texture_region() {
        let mut batch = QuadBatch::new();
        let icon = split_inline_markup("|A:bags-icon-addslots:14:14|a").remove(0);
        let InlinePiece::Icon(icon) = icon else {
            panic!("icon expected");
        };
        push_inline_icon(
            &mut batch,
            &icon,
            Rectangle::new(Point::ORIGIN, Size::new(14.0, 14.0)),
            1.0,
        );
        let lookup = wow_ui_sim::atlas::get_render_atlas_info("bags-icon-addslots")
            .expect("atlas in the table");
        assert_eq!(batch.texture_requests.len(), 1);
        assert!(
            batch.texture_requests[0]
                .path
                .starts_with(&format!("{}@crop:", lookup.info.file)),
            "{}",
            batch.texture_requests[0].path
        );
    }

    #[test]
    fn unknown_atlas_draws_nothing() {
        let mut batch = QuadBatch::new();
        let InlinePiece::Icon(icon) =
            split_inline_markup("|A:no-such-atlas-anywhere:14:14|a").remove(0)
        else {
            panic!("icon expected");
        };
        push_inline_icon(
            &mut batch,
            &icon,
            Rectangle::new(Point::ORIGIN, Size::new(14.0, 14.0)),
            1.0,
        );
        assert!(batch.vertices.is_empty());
    }
}
