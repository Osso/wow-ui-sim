//! SimpleHTML block presentation using the shared document layout.
use super::quad_builders::{FrameQuadEmit, WidgetTextRenderer, clip_recent_quads};
use iced::{Point, Rectangle, Size};
use wow_ui_sim::lua_api::simple_html::layout::{LaidOutBlock, layout_document};
use wow_ui_sim::render::shader::GLYPH_ATLAS_TEX_INDEX;
use wow_ui_sim::render::{GlyphAtlas, QuadBatch, WowFontSystem, emit_text_quads};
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
    let style = &block.style;
    let (scale, alpha) = presentation;
    let (r, g, b, a) = style.text_color;
    emit_text_quads(
        renderer.batch,
        renderer.font_sys,
        renderer.glyph_atlas,
        wow_ui_sim::render::glyph::StyledTextRequest {
            shape: wow_ui_sim::render::glyph::TextLayoutCacheRequest {
                text: &block.block.text,
                bounds,
                font_path: style.font.as_deref(),
                font_size: style.font_size * scale,
                word_wrap: true,
                max_lines: 0,
                spacing: style.spacing * scale,
                smooth_scaling: false,
            },
            style: wow_ui_sim::render::glyph::TextStyle {
                color: [r, g, b, a * alpha],
                justify_h: TextJustify::from_wow_str(&style.justify_h),
                justify_v: TextJustify::Left,
                shadow: None,
                shadow_offset: (0.0, 0.0),
                outline: text_outline(style.font_object.as_deref()),
                alpha_gradient: None,
            },
            pre_stripped: Some(&block.block.text),
        },
        GLYPH_ATLAS_TEX_INDEX,
    );
}

fn text_outline(flags: Option<&str>) -> TextOutline {
    match flags {
        Some("OUTLINE") => TextOutline::Outline,
        Some("THICKOUTLINE") => TextOutline::ThickOutline,
        _ => TextOutline::None,
    }
}
