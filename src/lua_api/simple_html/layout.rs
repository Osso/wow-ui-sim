//! One layout shared by content height, glyph emission and link hit testing.
//! Link rectangles come from the glyphs each block draws.
use super::{
    SimpleHtmlData, TextStyle,
    document::{Block, parse_document},
};
use crate::render::font::{LineRule, WowFontSystem, line_metrics};
#[cfg(feature = "gui")]
use crate::render::glyph::{InlineTextRequest, InlineTextRun};
#[cfg(feature = "gui")]
use crate::render::inline_layout::lay_out_block;
#[cfg(feature = "gui")]
use crate::render::inline_markup::has_inline_icons;
use crate::widget::{Frame, TextJustify};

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

/// Lay out the blocks of `frame` at `width` in frame units, of
/// `px_per_unit` screen pixels each.
pub fn layout_document(
    frame: &Frame,
    width: f32,
    fonts: &mut WowFontSystem,
    px_per_unit: f32,
) -> DocumentLayout {
    let rule = LineRule::Pixel { px_per_unit };
    let mut layout = DocumentLayout {
        blocks: Vec::new(),
        height: 0.0,
    };
    let data = frame.simple_html.as_ref();
    let format = data.map_or_else(
        || SimpleHtmlData::default().hyperlink_format,
        |data| data.hyperlink_format.clone(),
    );
    for block in parse_document(frame.text.as_deref().unwrap_or_default(), &format) {
        let style = block_style(frame, &block.role);
        let height = shape_block(&block, &style, (width, rule), fonts);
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

fn shape_block(
    block: &Block,
    style: &TextStyle,
    (width, rule): (f32, LineRule),
    fonts: &mut WowFontSystem,
) -> f32 {
    #[cfg(feature = "gui")]
    if has_inline_icons(&block.marked) {
        return shape_icon_block(block, style, (width, rule), fonts);
    }
    shape_text_block(block, style, (width, rule), fonts)
}

fn shape_text_block(
    block: &Block,
    style: &TextStyle,
    (width, rule): (f32, LineRule),
    fonts: &mut WowFontSystem,
) -> f32 {
    let Some(line) = line_metrics(style.font_size, style.spacing, rule) else {
        return 0.0;
    };
    let attrs = fonts.attrs_owned(style.font.as_deref());
    let metrics = cosmic_text::Metrics::new(style.font_size, line.height);
    let mut buffer = cosmic_text::Buffer::new(&mut fonts.font_system, metrics);
    buffer.set_size(&mut fonts.font_system, Some(width.max(1.0)), None);
    buffer.set_text(
        &mut fonts.font_system,
        &block.text,
        &attrs.as_attrs(),
        cosmic_text::Shaping::Advanced,
        None,
    );
    buffer.shape_until_scroll(&mut fonts.font_system, true);
    buffer
        .layout_runs()
        .count()
        .checked_sub(1)
        .map_or(0.0, |last| {
            last as f32 * (line.height + line.spacing) + line.height
        })
}

/// The request that lays out and draws a block with inline icons, by the
/// function FontStrings use. `scale` is in screen pixels per UI unit.
#[cfg(feature = "gui")]
pub fn block_inline_request<'a>(
    style: &'a TextStyle,
    runs: &'a [InlineTextRun<'a>],
    bounds: iced::Rectangle,
    (scale, rule): (f32, LineRule),
) -> InlineTextRequest<'a> {
    InlineTextRequest {
        runs,
        bounds,
        font_path: style.font.as_deref(),
        font_size: style.font_size * scale,
        icon_scale: scale,
        justify_h: TextJustify::from_wow_str(&style.justify_h),
        justify_v: TextJustify::Left,
        word_wrap: true,
        max_lines: 0,
        spacing: style.spacing * scale,
        rule,
        glyph_tex_index: crate::render::shader::GLYPH_ATLAS_TEX_INDEX,
        shadow_color: None,
        shadow_offset: (0.0, 0.0),
        outline: crate::widget::TextOutline::None,
        alpha: 1.0,
        indent: 0.0,
    }
}

/// Height of a block with inline icons.
#[cfg(feature = "gui")]
fn shape_icon_block(
    block: &Block,
    style: &TextStyle,
    (width, rule): (f32, LineRule),
    fonts: &mut WowFontSystem,
) -> f32 {
    let runs = [InlineTextRun {
        text: &block.marked,
        color: [1.0; 4],
    }];
    let bounds = iced::Rectangle::new(iced::Point::ORIGIN, iced::Size::new(width.max(1.0), 0.0));
    let request = block_inline_request(style, &runs, bounds, (1.0, rule));
    lay_out_block(fonts, &Default::default(), &request.layout_spec())
        .map_or(0.0, |block| block.total_height(request.line_spacing()))
}
