//! Text with inline texture and atlas escapes (`|T...|t`, `|A...|a`).
//!
//! The client draws these escapes as images in the line and makes room for
//! them, so text after an icon moves right by the icon's width. Text runs and
//! icons are laid out here piece by piece: text pieces are shaped and drawn by
//! [`emit_colored_text_quads`], icons become textured quads centered on their
//! line.

use crate::render::inline_markup::{
    InlineIcon, InlineIconSource, InlinePiece, split_inline_markup_with_colors,
};
use iced::{Point, Rectangle, Size};
use sim_render::wow_markup::{InlineColorChange, QualityOverrides};

use super::GlyphAtlas;
use super::text_emit::emit_colored_text_quads;
use crate::render::font::{WowFontSystem, line_height_for_font_size};
use crate::render::indented_wrap::line_x;
use crate::render::shader::{BlendMode, QuadBatch};
use crate::widget::TextJustify;

/// Text in one color, escapes included.
pub struct InlineTextRun<'a> {
    pub text: &'a str,
    pub color: [f32; 4],
}

/// Everything [`emit_inline_markup_quads`] needs besides the runs.
pub struct InlineTextRequest<'a> {
    pub runs: &'a [InlineTextRun<'a>],
    pub bounds: Rectangle,
    pub font_path: Option<&'a str>,
    /// Font size in screen pixels.
    pub font_size: f32,
    /// Screen pixels per UI unit, for the icon sizes and offsets the escapes
    /// give in UI units.
    pub icon_scale: f32,
    pub justify_h: TextJustify,
    pub justify_v: TextJustify,
    pub word_wrap: bool,
    pub max_lines: u32,
    pub spacing: f32,
    pub smooth_scaling: bool,
    pub glyph_tex_index: i32,
    pub shadow_color: Option<[f32; 4]>,
    pub shadow_offset: (f32, f32),
    pub outline: crate::widget::TextOutline,
    /// Alpha the icons are drawn with.
    pub alpha: f32,
    /// Indented-wrap offset in the units of `bounds`, or zero.
    pub indent: f32,
}

impl InlineTextRequest<'_> {
    /// The offset of line `index`; the first line has none.
    fn line_indent(&self, index: usize) -> f32 {
        if index == 0 { 0.0 } else { self.indent }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) enum InlineItem {
    Text(InlineText),
    Icon(InlineIcon),
}

/// Escape-free text of a line: the color of its run, and the `|c`/`|r`
/// changes inside it, counted in characters from its start.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct InlineText {
    pub(crate) text: String,
    pub(crate) color: [f32; 4],
    pub(crate) colors: Vec<InlineColorChange>,
}

/// A laid-out item: its x within the line and its size in screen pixels.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct PlacedItem {
    pub(crate) item: InlineItem,
    pub(crate) x: f32,
    pub(crate) width: f32,
    pub(crate) height: f32,
}

#[derive(Debug, Default, Clone, PartialEq)]
pub(crate) struct InlineLine {
    pub(crate) items: Vec<PlacedItem>,
    pub(crate) width: f32,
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
    let overrides = glyph_atlas.item_quality_overrides;
    let Some(block) = lay_out_block(font_system, &overrides, request) else {
        return;
    };
    let mut y = block_top(request, block.total_height(request.spacing));
    let mut target = InlineTarget {
        batch,
        font_system,
        glyph_atlas,
    };
    for (index, (line, &height)) in block.lines.iter().zip(&block.heights).enumerate() {
        let line_box = LineBox {
            x: line_start_x(request, index, line.width),
            y,
            height,
            text_height: block.line_height,
        };
        emit_inline_line(&mut target, request, line, &line_box, snap_icon_edge);
        y += height + request.spacing;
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
    let mut cursor = line_box.x;
    for placed in &line.items {
        let item_x = if snap_icon_edge {
            cursor
        } else {
            line_box.x + placed.x
        };
        cursor = emit_inline_item(target, request, line_box, placed, item_x);
    }
}

/// Paint one item at `item_x` and return where the next one starts.
fn emit_inline_item(
    target: &mut InlineTarget<'_>,
    request: &InlineTextRequest<'_>,
    line_box: &LineBox,
    placed: &PlacedItem,
    item_x: f32,
) -> f32 {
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
            item_x + placed.width
        }
        InlineItem::Icon(icon) => {
            let bounds = line_box.icon_bounds(item_x, placed, icon, request.icon_scale);
            push_inline_icon(target.batch, icon, bounds, request.alpha);
            crate::render::inline_markup::snap_icon_right_edge(item_x, placed.width)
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
    lay_out_block(font_system, &glyph_atlas.item_quality_overrides, request)
        .map_or(0.0, |block| block.total_height(request.spacing))
}

/// One piece of laid-out text and the box of its line it takes.
pub struct InlineTextBox {
    pub text: String,
    pub bounds: Rectangle,
}

/// The height and the text boxes of `request`, where
/// [`emit_inline_markup_quads`] draws them without snapping.
pub fn inline_text_layout(
    font_system: &mut WowFontSystem,
    request: &InlineTextRequest<'_>,
) -> (f32, Vec<InlineTextBox>) {
    let Some(block) = lay_out_block(font_system, &QualityOverrides::default(), request) else {
        return (0.0, Vec::new());
    };
    let total_height = block.total_height(request.spacing);
    let mut y = block_top(request, total_height);
    let mut boxes = Vec::new();
    for (index, (line, &height)) in block.lines.iter().zip(&block.heights).enumerate() {
        let x = line_start_x(request, index, line.width);
        boxes.extend(line.items.iter().filter_map(|placed| match &placed.item {
            InlineItem::Text(text) => Some(InlineTextBox {
                text: text.text.clone(),
                bounds: Rectangle::new(
                    Point::new(x + placed.x, y),
                    Size::new(placed.width, height),
                ),
            }),
            InlineItem::Icon(_) => None,
        }));
        y += height + request.spacing;
    }
    (total_height, boxes)
}

/// The laid-out lines of a request and their heights.
struct InlineBlock {
    lines: Vec<InlineLine>,
    heights: Vec<f32>,
    /// Height of a line of text, without icons.
    line_height: f32,
}

impl InlineBlock {
    fn total_height(&self, spacing: f32) -> f32 {
        self.heights.iter().sum::<f32>() + self.lines.len().saturating_sub(1) as f32 * spacing
    }
}

/// Where one line is drawn: its left edge, top and height, and the height of
/// its text.
struct LineBox {
    x: f32,
    y: f32,
    height: f32,
    text_height: f32,
}

impl LineBox {
    fn text_bounds(&self, x: f32, width: f32) -> Rectangle {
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

fn lay_out_block(
    font_system: &mut WowFontSystem,
    overrides: &QualityOverrides,
    request: &InlineTextRequest<'_>,
) -> Option<InlineBlock> {
    let line_height = line_height_for_font_size(request.font_size, request.smooth_scaling)?;
    let mut lines = layout_inline_runs(request, overrides, |text| {
        font_system.measure_text_advance(text, request.font_path, request.font_size)
    });
    if request.max_lines > 0 {
        lines.truncate(request.max_lines as usize);
    }
    let heights = line_box_heights(&lines, line_height);
    Some(InlineBlock {
        lines,
        heights,
        line_height,
    })
}

/// Height of each laid-out line: the text's line height, or its tallest
/// icon when that is taller. R88e.6 verifies this height increase. The
/// centering here is simulator policy; the native default vertical mode is UNKNOWN.
pub(crate) fn line_box_heights(lines: &[InlineLine], line_height: f32) -> Vec<f32> {
    lines
        .iter()
        .map(|line| {
            line.items
                .iter()
                .filter(|placed| matches!(placed.item, InlineItem::Icon(_)))
                .fold(line_height, |height, placed| height.max(placed.height))
        })
        .collect()
}

/// Break the runs into lines. A line ends at a line break and, with word
/// wrap, before a word or icon that would cross the right edge of the
/// bounds. R88e.6 verifies that accepted icon width enters the wrap check.
/// `measure` gives the pixel width of escape-free text.
pub(crate) fn layout_inline_runs(
    request: &InlineTextRequest<'_>,
    overrides: &QualityOverrides,
    mut measure: impl FnMut(&str) -> f32,
) -> Vec<InlineLine> {
    let line_height = line_height_for_font_size(request.font_size, request.smooth_scaling)
        .unwrap_or(request.font_size)
        / request.icon_scale;
    let mut lines = vec![InlineLine::default()];
    for run in request.runs {
        let (pieces, colors) = split_inline_markup_with_colors(run.text, overrides);
        let mut position = 0;
        for piece in pieces {
            match piece {
                InlinePiece::Text(text) => {
                    let piece = RunPiece {
                        text: &text,
                        position,
                        color: run.color,
                        colors: &colors,
                    };
                    place_text(&mut lines, request, piece, &mut measure);
                    position += text.chars().count();
                }
                InlinePiece::Icon(icon) => place_icon(&mut lines, request, icon, line_height),
            }
        }
    }
    lines
}

/// A text piece of a run: `position` is its first character in the run's
/// visible text, which the run's color changes count in.
struct RunPiece<'a> {
    text: &'a str,
    position: usize,
    color: [f32; 4],
    colors: &'a [InlineColorChange],
}

fn place_text(
    lines: &mut Vec<InlineLine>,
    request: &InlineTextRequest<'_>,
    piece: RunPiece<'_>,
    measure: &mut impl FnMut(&str) -> f32,
) {
    let mut position = piece.position;
    for (index, paragraph) in piece.text.split('\n').enumerate() {
        if index > 0 {
            lines.push(InlineLine::default());
            position += 1;
        }
        for chunk in text_chunks(paragraph, request.word_wrap) {
            let length = chunk.chars().count();
            let item = InlineItem::Text(InlineText {
                text: chunk.to_string(),
                color: piece.color,
                colors: span_colors(piece.colors, position, length),
            });
            let breakable = !chunk.trim().is_empty();
            let width = measure(chunk);
            place(lines, request, breakable, item, width, 0.0);
            position += length;
        }
    }
}

/// The changes that paint `length` characters from `start`, counted from
/// `start`. A color already in force there opens the list.
fn span_colors(
    changes: &[InlineColorChange],
    start: usize,
    length: usize,
) -> Vec<InlineColorChange> {
    let first = changes.partition_point(|change| change.scalar_position <= start);
    let carried = changes[..first].last().map(|change| InlineColorChange {
        scalar_position: 0,
        rgba: change.rgba,
    });
    let within = changes[first..]
        .iter()
        .take_while(|change| change.scalar_position < start + length)
        .map(|change| InlineColorChange {
            scalar_position: change.scalar_position - start,
            rgba: change.rgba,
        });
    carried.into_iter().chain(within).collect()
}

fn place_icon(
    lines: &mut Vec<InlineLine>,
    request: &InlineTextRequest<'_>,
    icon: InlineIcon,
    line_height: f32,
) {
    let (width, height) = icon.size(line_height);
    let (width, height) = (width * request.icon_scale, height * request.icon_scale);
    let item = InlineItem::Icon(icon);
    place(lines, request, true, item, width, height);
}

fn text_chunks(text: &str, word_wrap: bool) -> Vec<&str> {
    if text.is_empty() {
        Vec::new()
    } else if word_wrap {
        text.split_inclusive(char::is_whitespace).collect()
    } else {
        vec![text]
    }
}

fn place(
    lines: &mut Vec<InlineLine>,
    request: &InlineTextRequest<'_>,
    breakable: bool,
    item: InlineItem,
    width: f32,
    height: f32,
) {
    let wrap_width = request.bounds.width - request.line_indent(lines.len() - 1);
    let line = lines.last_mut().expect("layout keeps one line");
    if request.word_wrap && breakable && line.width > 0.0 && line.width + width > wrap_width {
        lines.push(InlineLine::default());
    }
    let line = lines.last_mut().expect("layout keeps one line");
    line.items.push(PlacedItem {
        item,
        x: line.width,
        width,
        height,
    });
    line.width += width;
}

fn line_start_x(request: &InlineTextRequest<'_>, index: usize, line_width: f32) -> f32 {
    let x = line_x(
        request.justify_h,
        request.bounds.width,
        line_width,
        request.line_indent(index),
    );
    request.bounds.x + x.max(0.0)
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
        crate::render::glyph::StyledTextRequest {
            shape: crate::render::glyph::TextLayoutCacheRequest {
                text: &span.text,
                bounds,
                font_path: request.font_path,
                font_size: request.font_size,
                word_wrap: false,
                max_lines: 0,
                spacing: 0.0,
                smooth_scaling: request.smooth_scaling,
                indent: 0.0,
            },
            style: inline_text_style(request, span.color),
            pre_stripped: Some(&span.text),
        },
        request.glyph_tex_index,
        &span.colors,
    );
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
            if let Some(path) = crate::manifest_interface_data::get_texture_path(*id) {
                let path = format!("Interface\\{}", path.replace('/', "\\"));
                push_file_icon(batch, &path, icon.tex_coords, bounds, tint);
            }
        }
        InlineIconSource::Atlas(name) => {
            if let Some(lookup) = crate::atlas::get_render_atlas_info(name) {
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
    use crate::render::inline_markup::split_inline_markup;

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
            justify_h: TextJustify::Left,
            justify_v: TextJustify::Left,
            word_wrap,
            max_lines: 0,
            spacing: 0.0,
            smooth_scaling: false,
            glyph_tex_index: 0,
            shadow_color: None,
            shadow_offset: (0.0, 0.0),
            outline: crate::widget::TextOutline::None,
            alpha: 1.0,
            indent: 0.0,
        }
    }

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
        let lines = layout_inline_runs(&request(&runs, 20.0, true), &Default::default(), measure);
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
                smooth_scaling: false,
                indent: 0.0,
            },
            style: inline_text_style(&base, WHITE),
            pre_stripped: None,
        }
    }

    /// Five pixels per character.
    fn measure(text: &str) -> f32 {
        text.chars().count() as f32 * 5.0
    }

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
                        (label, placed.x, placed.width)
                    })
                    .collect()
            })
            .collect()
    }

    // R88e.6 verifies width participation; the explicit-size outputs are INFERRED.
    #[test]
    fn icons_take_room_in_the_line() {
        let runs = [InlineTextRun {
            text: "|A:hud-backpack:14:14|a 3 |A:banker:0:0|a 2",
            color: [1.0; 4],
        }];
        let lines = layout_inline_runs(&request(&runs, 500.0, false), &Default::default(), measure);
        // 14 UI units at two pixels per unit; size 0 is the 29 px line of
        // the 24 px font.
        assert_eq!(
            summary(&lines),
            vec![vec![
                ("<icon>".into(), 0.0, 28.0),
                (" 3 ".into(), 28.0, 15.0),
                ("<icon>".into(), 43.0, 29.0),
                (" 2".into(), 72.0, 10.0),
            ]]
        );
        assert_eq!(lines[0].width, 82.0);
        let InlineItem::Icon(_) = &lines[0].items[0].item else {
            panic!("icon first");
        };
        assert_eq!(lines[0].items[0].height, 28.0);
    }

    // R88e.6 verifies line-height growth; the exact 32-unit size is INFERRED.
    #[test]
    fn a_tall_icon_raises_its_line() {
        let runs = [InlineTextRun {
            text: "a|T133784:32|t|nb",
            color: [1.0; 4],
        }];
        let lines = layout_inline_runs(&request(&runs, 500.0, false), &Default::default(), measure);
        assert_eq!(line_box_heights(&lines, 29.0), vec![64.0, 29.0]);
    }

    // R88e.6 verifies accepted icon width enters the wrap check; exact size is INFERRED.
    #[test]
    fn word_wrap_moves_an_icon_to_the_next_line() {
        let runs = [InlineTextRun {
            text: "abcd |T133784:10|t",
            color: [1.0; 4],
        }];
        let lines = layout_inline_runs(&request(&runs, 30.0, true), &Default::default(), measure);
        assert_eq!(
            summary(&lines),
            vec![
                vec![("abcd ".into(), 0.0, 25.0)],
                vec![("<icon>".into(), 0.0, 20.0)]
            ]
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
        let lines = layout_inline_runs(&request(&runs, 500.0, false), &Default::default(), measure);
        assert_eq!(
            summary(&lines),
            vec![
                vec![
                    ("a".into(), 0.0, 5.0),
                    ("<icon>".into(), 5.0, 10.0),
                    ("b".into(), 15.0, 5.0)
                ],
                vec![("c".into(), 0.0, 5.0)],
            ]
        );
    }

    #[test]
    fn atlas_icon_uses_its_own_texture_region() {
        let mut batch = QuadBatch::new();
        let icon = split_inline_markup("|A:hud-backpack:14:14|a").remove(0);
        let InlinePiece::Icon(icon) = icon else {
            panic!("icon expected");
        };
        push_inline_icon(
            &mut batch,
            &icon,
            Rectangle::new(Point::ORIGIN, Size::new(14.0, 14.0)),
            1.0,
        );
        let lookup =
            crate::atlas::get_render_atlas_info("hud-backpack").expect("atlas in the table");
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
