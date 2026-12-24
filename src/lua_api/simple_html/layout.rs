//! One layout shared by content height, glyph emission and link hit testing.
use super::{
    SimpleHtmlData, TextStyle,
    document::{Block, parse_document},
};
use crate::render::font::{WowFontSystem, line_height_for_font_size};
#[cfg(feature = "gui")]
use crate::render::glyph::{InlineTextBox, InlineTextRequest, InlineTextRun, inline_text_layout};
#[cfg(feature = "gui")]
use crate::render::inline_markup::has_inline_icons;
use crate::widget::{Frame, TextJustify};
use std::ops::Range;

pub struct LinkRegion {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    pub target: String,
    /// The full marked-up link.
    pub text: String,
}

impl LinkRegion {
    pub fn contains(&self, x: f32, y: f32) -> bool {
        x >= self.x && x < self.x + self.width && y >= self.y && y < self.y + self.height
    }
}

pub struct LaidOutBlock {
    pub block: Block,
    pub style: TextStyle,
    pub y: f32,
    pub height: f32,
}

pub struct DocumentLayout {
    pub blocks: Vec<LaidOutBlock>,
    pub links: Vec<LinkRegion>,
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

pub fn layout_document(frame: &Frame, width: f32, fonts: &mut WowFontSystem) -> DocumentLayout {
    let mut layout = DocumentLayout {
        blocks: Vec::new(),
        links: Vec::new(),
        height: 0.0,
    };
    let data = frame.simple_html.as_ref();
    let format = data.map_or_else(
        || SimpleHtmlData::default().hyperlink_format,
        |data| data.hyperlink_format.clone(),
    );
    for block in parse_document(frame.text.as_deref().unwrap_or_default(), &format) {
        let style = block_style(frame, &block.role);
        let (height, links) = shape_block(&block, &style, width, fonts);
        for mut link in links {
            link.y += layout.height;
            layout.links.push(link);
        }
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
    width: f32,
    fonts: &mut WowFontSystem,
) -> (f32, Vec<LinkRegion>) {
    #[cfg(feature = "gui")]
    if has_inline_icons(&block.marked) {
        return shape_icon_block(block, style, width, fonts);
    }
    shape_text_block(block, style, width, fonts)
}

fn shape_text_block(
    block: &Block,
    style: &TextStyle,
    width: f32,
    fonts: &mut WowFontSystem,
) -> (f32, Vec<LinkRegion>) {
    let Some(line_height) = line_height_for_font_size(style.font_size, false) else {
        return (0.0, Vec::new());
    };
    let attrs = fonts.attrs_owned(style.font.as_deref());
    let metrics = cosmic_text::Metrics::new(style.font_size, line_height);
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
    let mut links = Vec::new();
    let mut height = 0.0;
    for (row, run) in buffer.layout_runs().enumerate() {
        let y = row as f32 * (line_height + style.spacing);
        height = y + line_height;
        append_link_regions(&mut links, block, style, &run, (width, y, line_height));
    }
    (height, links)
}

fn append_link_regions(
    links: &mut Vec<LinkRegion>,
    block: &Block,
    style: &TextStyle,
    run: &cosmic_text::LayoutRun<'_>,
    geometry: (f32, f32, f32),
) {
    let (width, y, line_height) = geometry;
    let line_offset: usize = block
        .text
        .split_inclusive('\n')
        .take(run.line_i)
        .map(str::len)
        .sum();
    let x_offset = match TextJustify::from_wow_str(&style.justify_h) {
        TextJustify::Center => (width - run.line_w) / 2.0,
        TextJustify::Right => width - run.line_w,
        _ => 0.0,
    };
    for link in &block.links {
        let start = link.range.start.saturating_sub(line_offset);
        let end = link.range.end.saturating_sub(line_offset);
        let Some((left, right)) = glyph_span(run, start..end) else {
            continue;
        };
        links.push(LinkRegion {
            x: x_offset + left,
            y,
            width: right - left,
            height: line_height,
            target: link.target.clone(),
            text: link.text.clone(),
        });
    }
}

/// Left and right edge of the glyphs of `run` in the byte range `bytes`.
fn glyph_span(run: &cosmic_text::LayoutRun<'_>, bytes: Range<usize>) -> Option<(f32, f32)> {
    run.glyphs
        .iter()
        .filter(|glyph| bytes.start < glyph.end && glyph.start < bytes.end)
        .map(|glyph| (glyph.x, glyph.x + glyph.w))
        .reduce(|all, one| (all.0.min(one.0), all.1.max(one.1)))
}

/// The request that lays out and draws a block with inline icons, by the
/// function FontStrings use. `scale` is in screen pixels per UI unit.
#[cfg(feature = "gui")]
pub fn block_inline_request<'a>(
    style: &'a TextStyle,
    runs: &'a [InlineTextRun<'a>],
    bounds: iced::Rectangle,
    scale: f32,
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
        smooth_scaling: false,
        glyph_tex_index: crate::render::shader::GLYPH_ATLAS_TEX_INDEX,
        shadow_color: None,
        shadow_offset: (0.0, 0.0),
        outline: crate::widget::TextOutline::None,
        alpha: 1.0,
        indent: 0.0,
    }
}

/// Height and link regions of a block with inline icons. The icons are not
/// click targets.
#[cfg(feature = "gui")]
fn shape_icon_block(
    block: &Block,
    style: &TextStyle,
    width: f32,
    fonts: &mut WowFontSystem,
) -> (f32, Vec<LinkRegion>) {
    let runs = [InlineTextRun {
        text: &block.marked,
        color: [1.0; 4],
    }];
    let bounds = iced::Rectangle::new(iced::Point::ORIGIN, iced::Size::new(width.max(1.0), 0.0));
    let request = block_inline_request(style, &runs, bounds, 1.0);
    let (height, boxes) = inline_text_layout(fonts, &request);
    let mut links = Vec::new();
    let mut offset = 0;
    for piece in &boxes {
        let Some(found) = block.text[offset..].find(&piece.text) else {
            continue;
        };
        let start = offset + found;
        offset = start + piece.text.len();
        let measure =
            |text: &str| fonts.measure_text_advance(text, request.font_path, request.font_size);
        append_piece_links(&mut links, block, start, piece, measure);
    }
    (height, links)
}

/// The link regions of one piece of text, which starts at byte `start` of the
/// block's text. `measure` gives the width of the start of the piece.
#[cfg(feature = "gui")]
fn append_piece_links(
    links: &mut Vec<LinkRegion>,
    block: &Block,
    start: usize,
    piece: &InlineTextBox,
    mut measure: impl FnMut(&str) -> f32,
) {
    let end = start + piece.text.len();
    for link in &block.links {
        let from = link.range.start.max(start);
        let to = link.range.end.min(end);
        if from >= to {
            continue;
        }
        let left = measure(&piece.text[..from - start]);
        links.push(LinkRegion {
            x: piece.bounds.x + left,
            y: piece.bounds.y,
            width: measure(&piece.text[..to - start]) - left,
            height: piece.bounds.height,
            target: link.target.clone(),
            text: link.text.clone(),
        });
    }
}
