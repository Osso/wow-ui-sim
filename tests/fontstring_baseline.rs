//! The baseline of a line comes from the ascender and descender of the face,
//! and an outline moves the glyphs down (answer 213).

use iced::Rectangle;
use wow_ui_sim::render::font::{LineRule, WowFontSystem};
use wow_ui_sim::render::glyph::{
    GlyphAtlas, StyledTextRequest, TextLayoutCacheRequest, TextStyle, emit_text_quads,
};
use wow_ui_sim::render::shader::QuadBatch;
use wow_ui_sim::widget::{TextJustify, TextOutline};

const FONT: &[u8] = include_bytes!("fixtures/overhang_font/overhang.ttf");

/// The fixture with `hhea` ascender 900 and descender -300: with its 1.2 em a
/// line-centred baseline and the native one differ.
fn tall_font() -> Vec<u8> {
    let mut font = FONT.to_vec();
    let tables = u16::from_be_bytes([font[4], font[5]]) as usize;
    let record = (0..tables)
        .map(|index| 12 + 16 * index)
        .find(|&record| &font[record..record + 4] == b"hhea")
        .unwrap();
    let offset = u32::from_be_bytes(font[record + 8..record + 12].try_into().unwrap()) as usize;
    font[offset + 4..offset + 6].copy_from_slice(&900_i16.to_be_bytes());
    font[offset + 6..offset + 8].copy_from_slice(&(-300_i16).to_be_bytes());
    font
}

/// The top of each glyph quad of `text` at size 20 in a box from y 100.
fn glyph_tops(text: &str, outline: TextOutline) -> Vec<f32> {
    let mut fonts = WowFontSystem::new_without_casc();
    assert!(fonts.register_font("Fonts\\Tall.ttf", tall_font()));
    let mut batch = QuadBatch::new();
    let request = StyledTextRequest {
        shape: TextLayoutCacheRequest {
            text,
            bounds: Rectangle::new(iced::Point::new(0.0, 100.0), iced::Size::new(200.0, 80.0)),
            font_path: Some("Fonts\\Tall.ttf"),
            font_size: 20.0,
            word_wrap: false,
            max_lines: 0,
            spacing: 3.0,
            rule: LineRule::Pixel { px_per_unit: 1.0 },
            indent: 0.0,
        },
        style: TextStyle {
            color: [1.0; 4],
            shadow: None,
            shadow_offset: (0.0, 0.0),
            outline,
            justify_h: TextJustify::Left,
            justify_v: TextJustify::Left,
            alpha_gradient: None,
        },
        pre_stripped: None,
    };
    emit_text_quads(&mut batch, &mut fonts, &mut GlyphAtlas::new(), request, 0);
    batch
        .vertices
        .chunks(4)
        .map(|quad| quad[0].position[1])
        .collect()
}

// Baseline floor(20 x 900 / 1200 + 0.5) = 15; the box of `n` is 14 px high.
// The second line starts P + S = 23 px lower.
#[test]
fn the_baseline_is_the_ascender_share_of_the_line() {
    assert_eq!(glyph_tops("n\nn", TextOutline::None), [101.0, 124.0]);
}

// The last quad is the glyph itself, after the 8 quads of the outline.
#[test]
fn an_outline_moves_the_glyph_down_by_one_or_two_pixels() {
    for (outline, top) in [
        (TextOutline::Outline, 102.0),
        (TextOutline::ThickOutline, 103.0),
    ] {
        assert_eq!(glyph_tops("n", outline).last(), Some(&top));
    }
}
