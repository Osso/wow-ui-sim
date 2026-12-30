//! One layout shared by content height, glyph emission and link hit testing.
//! Link rectangles come from the glyphs each block draws.
use super::{
    SimpleHtmlData, TextStyle,
    document::{Block, parse_document},
};
use crate::render::font::{
    LineRule, TextFace, WowFontSystem, ceil_to_pixel, line_metrics, shadow_room,
};
#[cfg(feature = "gui")]
use crate::render::glyph::InlineTextRequest;
use crate::render::indented_wrap::wrap_limit;
use crate::render::inline_layout::{InlineLayoutSpec, InlineTextRun, lay_out_block};
use crate::render::inline_markup::{WindowShape, has_inline_icons};
use crate::render::letter_steps::ShapeLimits;
use crate::widget::{Frame, TextOutline};

pub struct LaidOutBlock {
    pub block: Block,
    pub style: TextStyle,
    pub y: f32,
    pub height: f32,
}

pub struct DocumentLayout {
    pub blocks: Vec<LaidOutBlock>,
    pub height: f32,
}

pub fn block_style(frame: &Frame, role: &str) -> TextStyle {
    if let Some(style) = frame
        .simple_html
        .as_ref()
        .and_then(|data| data.text_styles.get(role))
    {
        return style.clone();
    }
    frame_style(frame)
}

/// The style of a block whose role has none of its own.
pub fn frame_style(frame: &Frame) -> TextStyle {
    TextStyle {
        font: frame.font.clone(),
        font_size: frame.font_size,
        text_color: (
            frame.text_color.r,
            frame.text_color.g,
            frame.text_color.b,
            frame.text_color.a,
        ),
        spacing: frame.text_line_spacing,
        justify_h: frame.justify_h.as_h_str().to_string(),
        ..TextStyle::default()
    }
}

/// The screen that a document is laid out for.
#[derive(Clone, Copy, PartialEq)]
pub struct LineGrid {
    /// Screen pixels per unit of the layout.
    pub px_per_unit: f32,
    pub window: WindowShape,
}

impl LineGrid {
    pub fn rule(self) -> LineRule {
        LineRule::Pixel {
            px_per_unit: self.px_per_unit,
        }
    }
}

/// Lay out the blocks of `frame` at `width` in frame units.
pub fn layout_document(
    frame: &Frame,
    width: f32,
    fonts: &mut WowFontSystem,
    grid: LineGrid,
) -> DocumentLayout {
    let mut layout = DocumentLayout {
        blocks: Vec::new(),
        height: 0.0,
    };
    for block in frame_blocks(frame) {
        let style = block_style(frame, &block.role);
        let string_height = shape_block(&block, &style, (width, grid), fonts);
        let height = block_height(frame, string_height, style.spacing, grid.px_per_unit);
        layout.blocks.push(LaidOutBlock {
            block,
            style,
            y: layout.height,
            height,
        });
        layout.height += height;
    }
    layout
}

/// The blocks of the text of `frame`.
fn frame_blocks(frame: &Frame) -> Vec<Block> {
    let format = frame.simple_html.as_ref().map_or_else(
        || SimpleHtmlData::default().hyperlink_format,
        |data| data.hyperlink_format.clone(),
    );
    parse_document(frame.text.as_deref().unwrap_or_default(), &format)
}

/// The height of a block: its string height and one more spacing, rounded up
/// to a pixel at scale 1 (answer 213). `px_per_unit` includes the frame scale.
fn block_height(frame: &Frame, string_height: f32, spacing: f32, px_per_unit: f32) -> f32 {
    if string_height <= 0.0 {
        return 0.0;
    }
    let unscaled = px_per_unit / frame.effective_scale.max(f32::EPSILON);
    ceil_to_pixel(string_height + spacing, unscaled)
}

fn shape_block(
    block: &Block,
    style: &TextStyle,
    (width, grid): (f32, LineGrid),
    fonts: &mut WowFontSystem,
) -> f32 {
    if has_inline_icons(&block.marked) {
        return shape_icon_block(block, style, (width, grid), fonts);
    }
    shape_text_block(block, style, (width, grid), fonts)
}

fn shape_text_block(
    block: &Block,
    style: &TextStyle,
    (width, grid): (f32, LineGrid),
    fonts: &mut WowFontSystem,
) -> f32 {
    let Some(line) = line_metrics(style.font_size, style.spacing, grid.rule()) else {
        return 0.0;
    };
    let face = block_face(style, (1.0, grid));
    let limits = ShapeLimits::wrapped(Some(wrap_limit(width, &face)));
    let Some(buffer) = fonts.shape_text((&block.text, None), &face, limits) else {
        return 0.0;
    };
    buffer
        .layout_runs()
        .count()
        .checked_sub(1)
        .map_or(0.0, |last| {
            last as f32 * (line.height + line.spacing) + line.height
        })
}

/// The font of a block, at `scale` screen pixels per UI unit.
fn block_face(style: &TextStyle, (scale, grid): (f32, LineGrid)) -> TextFace<'_> {
    TextFace {
        path: style.font.as_deref(),
        size: style.font_size * scale,
        outline: TextOutline::None,
        shadow_room: shadow_room(style.shadow_offset),
        rule: grid.rule(),
        window: grid.window,
    }
}

/// How the lines of a block with inline icons break. `scale` is in screen
/// pixels per UI unit.
fn block_layout_spec<'a>(
    style: &'a TextStyle,
    runs: &'a [InlineTextRun<'a>],
    wrap_width: f32,
    (scale, grid): (f32, LineGrid),
) -> InlineLayoutSpec<'a> {
    InlineLayoutSpec {
        runs,
        face: block_face(style, (scale, grid)),
        wrap_width,
        breaks: cosmic_text::Wrap::WordOrGlyph,
        max_lines: 0,
        indent: 0.0,
    }
}

/// The request that lays out and draws a block with inline icons, by the
/// function FontStrings use. `scale` is in screen pixels per UI unit.
#[cfg(feature = "gui")]
pub fn block_inline_request<'a>(
    style: &'a TextStyle,
    runs: &'a [InlineTextRun<'a>],
    bounds: iced::Rectangle,
    (scale, grid): (f32, LineGrid),
) -> InlineTextRequest<'a> {
    let spec = block_layout_spec(style, runs, bounds.width, (scale, grid));
    InlineTextRequest {
        runs: spec.runs,
        bounds,
        font_path: spec.face.path,
        font_size: spec.face.size,
        icon_scale: scale,
        window: spec.face.window,
        justify_h: crate::widget::TextJustify::from_wow_str(&style.justify_h),
        justify_v: crate::widget::TextJustify::Left,
        word_wrap: true,
        max_lines: spec.max_lines,
        spacing: style.spacing * scale,
        rule: spec.face.rule,
        glyph_tex_index: crate::render::shader::GLYPH_ATLAS_TEX_INDEX,
        shadow_color: None,
        shadow_offset: style.shadow_offset,
        outline: spec.face.outline,
        alpha: 1.0,
        indent: spec.indent,
    }
}

/// Height of a block with inline icons.
fn shape_icon_block(
    block: &Block,
    style: &TextStyle,
    (width, grid): (f32, LineGrid),
    fonts: &mut WowFontSystem,
) -> f32 {
    let runs = [InlineTextRun {
        text: &block.marked,
        color: [1.0; 4],
    }];
    let spec = block_layout_spec(style, &runs, width.max(1.0), (1.0, grid));
    let spacing =
        line_metrics(style.font_size, style.spacing, grid.rule()).map_or(0.0, |line| line.spacing);
    lay_out_block(fonts, &Default::default(), &spec)
        .map_or(0.0, |block| block.total_height(spacing))
}

#[cfg(test)]
mod tests {
    use super::*;

    const GRID: LineGrid = LineGrid {
        px_per_unit: 1.0,
        window: WindowShape::STANDARD,
    };

    fn block(text: &str) -> Block {
        parse_document(&format!("<p>{text}</p>"), "|H%s|h%s|h").remove(0)
    }

    fn style() -> TextStyle {
        TextStyle {
            font_size: 14.0,
            ..TextStyle::default()
        }
    }

    fn icon_line_width(block: &Block, fonts: &mut WowFontSystem) -> f32 {
        let style = style();
        let runs = [InlineTextRun {
            text: &block.marked,
            color: [1.0; 4],
        }];
        let spec = block_layout_spec(&style, &runs, 1000.0, (1.0, GRID));
        lay_out_block(fonts, &Default::default(), &spec)
            .expect("the size gives a line")
            .lines[0]
            .width
    }

    /// One line is 14 high. The drawing wraps at `wrap_limit`, so a width that is
    /// smaller by a rounding error still holds the line.
    fn assert_one_line_in(block: &Block, width: f32, fonts: &mut WowFontSystem) {
        let mut height = |width| shape_block(block, &style(), (width, GRID), fonts);
        assert_eq!(height(width), 14.0, "exact width");
        assert_eq!(height(width - 0.005), 14.0, "rounding error");
        assert_eq!(height(width - 1.0), 28.0, "too narrow");
    }

    #[test]
    fn a_line_that_fits_exactly_is_one_line_with_and_without_an_icon() {
        let mut fonts = WowFontSystem::new();
        let width = fonts.measure_text_advance(("A A", None), &block_face(&style(), (1.0, GRID)));
        assert_one_line_in(&block("A A"), width, &mut fonts);

        // 11 * 14 / 11.2 = 13.75, below the line height.
        let with_icon = block(r"|TInterface\Icons\Tall:11|tA A");
        let width = icon_line_width(&with_icon, &mut fonts);
        assert_one_line_in(&with_icon, width, &mut fonts);
    }
}
