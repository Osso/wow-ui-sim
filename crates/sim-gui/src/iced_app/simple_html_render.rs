//! SimpleHTML block presentation using the shared document layout.
use super::quad_builders::{FrameQuadEmit, WidgetTextRenderer, clip_text_sides};
use iced::{Point, Rectangle, Size};
use wow_ui_sim::lua_api::simple_html::TextStyle as BlockStyle;
use wow_ui_sim::lua_api::simple_html::layout::{
    LaidOutBlock, LineGrid, block_inline_request, layout_document,
};
use wow_ui_sim::render::glyph::{
    InlineTextRequest, InlineTextRun, SpanRect, StyledTextRequest, TextLayoutCacheRequest,
    TextStyle, emit_inline_markup_quads, emit_styled_text_quads, inline_text_span_rects,
    styled_text_span_rects,
};
use wow_ui_sim::render::inline_markup::has_inline_icons;
use wow_ui_sim::render::{GlyphAtlas, QuadBatch, WowFontSystem};
use wow_ui_sim::widget::{TextJustify, TextOutline};

pub(super) fn emit_simple_html(
    batch: &mut QuadBatch,
    text_ctx: &mut Option<(&mut WowFontSystem, &mut GlyphAtlas)>,
    frame: &FrameQuadEmit<'_>,
) {
    let Some((fonts, atlas)) = text_ctx else {
        return;
    };
    let scale =
        frame.widget.effective_scale.max(f32::EPSILON) * wow_ui_sim::render::texture::UI_SCALE;
    let grid = atlas_grid(atlas, 1.0);
    let width = frame.bounds.width / scale;
    let layout = layout_document(frame.widget, width, fonts, atlas_grid(atlas, scale));
    let mut renderer = WidgetTextRenderer {
        batch,
        font_sys: fonts,
        glyph_atlas: atlas,
    };
    let presentation = (scale, frame.eff_alpha, grid);
    for block in layout.blocks {
        let bounds = block_bounds(frame.bounds, &block, scale);
        let start = renderer.batch.vertices.len();
        emit_block(&mut renderer, &block, bounds, presentation);
        let justify_h = paint_style(&block.style, frame.eff_alpha).justify_h;
        let sides = renderer
            .glyph_atlas
            .text_sides(bounds, justify_h, grid.rule());
        clip_text_sides(renderer.batch, start, sides);
    }
}

/// The screen that `atlas` draws on, for layout units of `scale` screen units.
pub(super) fn atlas_grid(atlas: &GlyphAtlas, scale: f32) -> LineGrid {
    LineGrid {
        px_per_unit: atlas.line_px_per_unit() * scale,
        window: atlas.window_shape(),
    }
}

fn emit_block(
    renderer: &mut WidgetTextRenderer<'_>,
    block: &LaidOutBlock,
    bounds: Rectangle,
    presentation: (f32, f32, LineGrid),
) {
    if has_inline_icons(&block.block.marked) {
        emit_icon_block(renderer, block, bounds, presentation);
    } else {
        emit_text_block(renderer, block, bounds, presentation);
    }
}

fn emit_text_block(
    renderer: &mut WidgetTextRenderer<'_>,
    block: &LaidOutBlock,
    bounds: Rectangle,
    presentation: (f32, f32, LineGrid),
) {
    let request = text_block_request(block, bounds, presentation);
    emit_styled_text_quads(
        renderer.batch,
        renderer.font_sys,
        renderer.glyph_atlas,
        request,
    );
}

/// The text of a block without icons as drawing and hit tests lay it out.
fn text_block_request<'a>(
    block: &'a LaidOutBlock,
    bounds: Rectangle,
    (scale, alpha, grid): (f32, f32, LineGrid),
) -> StyledTextRequest<'a> {
    let style = &block.style;
    let shape = TextLayoutCacheRequest {
        text: &block.block.marked,
        bounds,
        font_path: style.font.as_deref(),
        font_size: style.font_size * scale,
        word_wrap: true,
        max_lines: 0,
        spacing: style.spacing * scale,
        rule: grid.rule(),
        indent: 0.0,
    };
    StyledTextRequest {
        shape,
        style: paint_style(style, alpha),
        pre_stripped: Some(&block.block.text),
    }
}

/// A block with inline icons is drawn by the function FontStrings use.
fn emit_icon_block(
    renderer: &mut WidgetTextRenderer<'_>,
    block: &LaidOutBlock,
    bounds: Rectangle,
    presentation: (f32, f32, LineGrid),
) {
    let runs = icon_block_runs(block, presentation.1);
    let request = icon_block_request(block, &runs, bounds, presentation);
    emit_inline_markup_quads(
        renderer.batch,
        renderer.font_sys,
        renderer.glyph_atlas,
        &request,
        true,
    );
}

fn icon_block_runs(block: &LaidOutBlock, alpha: f32) -> [InlineTextRun<'_>; 1] {
    [InlineTextRun {
        text: &block.block.marked,
        color: paint_style(&block.style, alpha).color,
    }]
}

fn icon_block_request<'a>(
    block: &'a LaidOutBlock,
    runs: &'a [InlineTextRun<'a>],
    bounds: Rectangle,
    (scale, alpha, grid): (f32, f32, LineGrid),
) -> InlineTextRequest<'a> {
    let style = paint_style(&block.style, alpha);
    InlineTextRequest {
        outline: style.outline,
        alpha: style.color[3],
        indent: 0.0,
        ..block_inline_request(&block.style, runs, bounds, (scale, grid))
    }
}

/// The rectangles of the links of one block where [`emit_block`] draws them;
/// `span` is the index of the link in the block.
pub(super) fn block_link_rects(
    fonts: &mut WowFontSystem,
    atlas: &mut GlyphAtlas,
    block: &LaidOutBlock,
    bounds: Rectangle,
    scale: f32,
) -> Vec<SpanRect> {
    let spans = block.block.link_spans();
    if spans.is_empty() {
        return Vec::new();
    }
    let presentation = (scale, 1.0, atlas_grid(atlas, 1.0));
    if has_inline_icons(&block.block.marked) {
        let runs = icon_block_runs(block, 1.0);
        let request = icon_block_request(block, &runs, bounds, presentation);
        inline_text_span_rects(fonts, atlas, &request, true, &spans)
    } else {
        let request = text_block_request(block, bounds, presentation);
        styled_text_span_rects(fonts, atlas, request, &spans)
    }
}

/// The screen rectangle of a block of the SimpleHTML frame at `frame`.
pub(super) fn block_bounds(frame: Rectangle, block: &LaidOutBlock, scale: f32) -> Rectangle {
    Rectangle::new(
        Point::new(frame.x, frame.y + block.y * scale),
        Size::new(frame.width, block.height * scale),
    )
}

fn paint_style(style: &BlockStyle, alpha: f32) -> TextStyle {
    let (r, g, b, a) = style.text_color;
    TextStyle {
        color: [r, g, b, a * alpha],
        justify_h: TextJustify::from_wow_str(&style.justify_h),
        justify_v: TextJustify::Left,
        shadow: None,
        shadow_offset: style.shadow_offset,
        outline: text_outline(style.font_object.as_deref()),
        alpha_gradient: None,
    }
}

fn text_outline(flags: Option<&str>) -> TextOutline {
    match flags {
        Some("OUTLINE") => TextOutline::Outline,
        Some("THICKOUTLINE") => TextOutline::ThickOutline,
        _ => TextOutline::None,
    }
}

#[cfg(test)]
#[path = "simple_html_render_tests.rs"]
mod tests;
