//! SimpleHTML block presentation using the shared document layout.
use super::quad_builders::{FrameQuadEmit, WidgetTextRenderer, clip_recent_quads};
use iced::{Point, Rectangle, Size};
use wow_ui_sim::lua_api::simple_html::TextStyle as BlockStyle;
use wow_ui_sim::lua_api::simple_html::layout::{
    LaidOutBlock, block_inline_request, layout_document,
};
use wow_ui_sim::render::glyph::{
    InlineTextRequest, InlineTextRun, StyledTextRequest, TextLayoutCacheRequest, TextStyle,
    emit_inline_markup_quads, emit_styled_text_quads,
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
    let layout = layout_document(frame.widget, frame.bounds.width / scale, fonts);
    let mut renderer = WidgetTextRenderer {
        batch,
        font_sys: fonts,
        glyph_atlas: atlas,
    };
    for block in layout.blocks {
        let bounds = Rectangle::new(
            Point::new(frame.bounds.x, frame.bounds.y + block.y * scale),
            Size::new(frame.bounds.width, block.height * scale),
        );
        let start = renderer.batch.vertices.len();
        emit_block(&mut renderer, &block, bounds, (scale, frame.eff_alpha));
        clip_recent_quads(renderer.batch, start, bounds);
    }
}

fn emit_block(
    renderer: &mut WidgetTextRenderer<'_>,
    block: &LaidOutBlock,
    bounds: Rectangle,
    presentation: (f32, f32),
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
    presentation: (f32, f32),
) {
    let style = &block.style;
    let (scale, alpha) = presentation;
    let shape = TextLayoutCacheRequest {
        text: &block.block.marked,
        bounds,
        font_path: style.font.as_deref(),
        font_size: style.font_size * scale,
        word_wrap: true,
        max_lines: 0,
        spacing: style.spacing * scale,
        smooth_scaling: false,
        indent: 0.0,
    };
    let request = StyledTextRequest {
        shape,
        style: paint_style(style, alpha),
        pre_stripped: Some(&block.block.text),
    };
    emit_styled_text_quads(
        renderer.batch,
        renderer.font_sys,
        renderer.glyph_atlas,
        request,
    );
}

/// A block with inline icons is drawn by the function FontStrings use.
fn emit_icon_block(
    renderer: &mut WidgetTextRenderer<'_>,
    block: &LaidOutBlock,
    bounds: Rectangle,
    (scale, alpha): (f32, f32),
) {
    let paint = paint_style(&block.style, alpha);
    let runs = [InlineTextRun {
        text: &block.block.marked,
        color: paint.color,
    }];
    let request = InlineTextRequest {
        outline: paint.outline,
        alpha,
        indent: 0.0,
        ..block_inline_request(&block.style, &runs, bounds, scale)
    };
    emit_inline_markup_quads(
        renderer.batch,
        renderer.font_sys,
        renderer.glyph_atlas,
        &request,
        true,
    );
}

fn paint_style(style: &BlockStyle, alpha: f32) -> TextStyle {
    let (r, g, b, a) = style.text_color;
    TextStyle {
        color: [r, g, b, a * alpha],
        justify_h: TextJustify::from_wow_str(&style.justify_h),
        justify_v: TextJustify::Left,
        shadow: None,
        shadow_offset: (0.0, 0.0),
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
