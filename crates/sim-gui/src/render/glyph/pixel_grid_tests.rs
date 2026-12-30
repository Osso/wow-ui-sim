//! Text starts on whole pixels, once per text (answer 286 d).

use super::PixelGrid;
use crate::render::glyph::{
    GlyphAtlas, StyledTextRequest, TextLayoutCacheRequest, TextStyle, emit_text_quads,
};
use crate::render::shader::QuadBatch;
use iced::{Point, Rectangle, Size};
use wow_ui_sim::font::{LineRule, WowFontSystem};
use wow_ui_sim::widget::{TextJustify, TextOutline};

const PIXEL: LineRule = LineRule::Pixel { px_per_unit: 1.0 };

fn smooth(px_per_unit: f32) -> LineRule {
    LineRule::Smooth {
        px_per_unit,
        face_ratio: 1.0,
        drawn: true,
    }
}

/// The top left of each glyph of `text` in picture pixels, at the font size of
/// a 12 unit font in a frame of scale 0.71.
fn corners(text: &str, at: Point, rule: LineRule, scale: f32) -> Vec<[f32; 2]> {
    let request = StyledTextRequest {
        shape: TextLayoutCacheRequest {
            text,
            bounds: Rectangle::new(at, Size::new(150.0, 40.0)),
            font_path: None,
            font_size: 12.0 * 0.71,
            word_wrap: false,
            max_lines: 0,
            spacing: 0.0,
            rule,
            indent: 0.0,
        },
        style: TextStyle {
            color: [1.0; 4],
            shadow: None,
            shadow_offset: (0.0, 0.0),
            outline: TextOutline::None,
            justify_h: TextJustify::Left,
            justify_v: TextJustify::Left,
            alpha_gradient: None,
        },
        pre_stripped: None,
    };
    let mut batch = QuadBatch::new();
    let mut atlas = GlyphAtlas::with_raster_scale(scale);
    emit_text_quads(
        &mut batch,
        &mut WowFontSystem::new(),
        &mut atlas,
        request,
        0,
    );
    let quads = batch.vertices.chunks(4);
    quads
        .map(|quad| quad[0].position.map(|value| value * scale))
        .collect()
}

fn assert_moved(from: &[[f32; 2]], to: &[[f32; 2]], by: [f32; 2]) {
    assert!(!from.is_empty());
    assert_eq!(from.len(), to.len());
    for (from, to) in from.iter().zip(to) {
        for axis in 0..2 {
            let moved = to[axis] - from[axis];
            assert!((moved - by[axis]).abs() < 0.001, "{from:?} {to:?} {by:?}");
        }
    }
}

// The text of `WRAP-SCALE.md` that lost a pixel row at a top of 5/8 pixel.
#[test]
fn a_fractional_top_moves_all_letters_to_the_next_pixel_row() {
    let text = "Requires Level 90";
    // Also after a changed `SetTextHeight` (answer 289).
    let scaled = LineRule::Scaled {
        px_per_unit: 1.0,
        face_ratio: 1.0,
    };
    for rule in [PIXEL, scaled] {
        let whole = corners(text, Point::ORIGIN, rule, 1.0);
        assert!(whole.iter().flatten().all(|value| value.fract() == 0.0));
        let fractional = corners(text, Point::new(0.625, 0.625), rule, 1.0);
        assert_moved(&whole, &fractional, [0.0, 1.0]);
    }
}

// After `SetSmoothScaling(true)` the origin is not rounded, at any scale.
#[test]
fn smooth_text_keeps_its_fractional_origin() {
    for scale in [1.0, 2.0] {
        let whole = corners("Mi\nMi", Point::ORIGIN, smooth(scale), scale);
        let at = Point::new(0.375 / scale, 0.625 / scale);
        let fractional = corners("Mi\nMi", at, smooth(scale), scale);
        assert_moved(&whole, &fractional, [0.375, 0.625]);
    }
}

fn start(x: f32, width: f32, justify_h: TextJustify, line_width: f32) -> f32 {
    let bounds = Rectangle::new(Point::new(x, 0.0), Size::new(width, 10.0));
    PixelGrid::new(PIXEL, 1.0).line_start(bounds, justify_h, line_width, 0.0)
}

// The example of the answer: a top 100.4 pixels above the bottom of a 768
// pixel screen is drawn at 100, a left of 20.7 at 20.
#[test]
fn the_top_goes_down_and_the_left_goes_left() {
    let grid = PixelGrid::new(PIXEL, 1.0);
    assert_eq!(grid.block_top(768.0 - 100.4), 768.0 - 100.0);
    assert_eq!(start(20.7, 50.0, TextJustify::Left, 30.0), 20.0);
}

// The center 55.5 goes to 55 once; the lines go -10.5 and -10 from there.
#[test]
fn each_line_rounds_its_own_offset_from_one_anchor() {
    assert_eq!(start(10.5, 90.0, TextJustify::Center, 21.0), 44.0);
    assert_eq!(start(10.5, 90.0, TextJustify::Center, 20.0), 45.0);
    assert_eq!(start(10.5, 90.0, TextJustify::Right, 20.4), 80.0);
}

// The tolerance is our choice; native is UNKNOWN.
#[test]
fn a_rounding_error_at_a_whole_pixel_moves_nothing() {
    let grid = PixelGrid::new(PIXEL, 1.0);
    assert_eq!(grid.block_top(100.001), 100.0);
    assert_eq!(start(99.999, 50.0, TextJustify::Left, 30.0), 100.0);
}

#[test]
fn the_sides_hold_a_line_as_wide_as_the_bounds() {
    let bounds = Rectangle::new(Point::new(20.7, 5.5), Size::new(50.4, 10.0));
    let sides = PixelGrid::new(PIXEL, 1.0).sides(bounds, TextJustify::Left);
    assert_eq!((sides.x, sides.width), (20.0, 51.0));
    assert_eq!((sides.y, sides.height), (5.5, 10.0));
    let exact = PixelGrid::new(smooth(1.0), 1.0).sides(bounds, TextJustify::Left);
    assert_eq!(exact, bounds);
}

// The examples of answer 289, and the numbers that `<Offset x="1" y="-1"/>` stores
// (answer 290); layout y points down.
#[test]
fn a_shadow_goes_whole_screen_pixels_at_every_scale() {
    for (offset, pixels) in [
        ((1.0, -1.0), (1.0, 1.0)),
        ((0.5, -0.5), (0.0, 1.0)),
        ((1.5, -1.5), (1.0, 2.0)),
        ((-0.5, 0.5), (-1.0, 0.0)),
        ((0.000_781_25, -0.000_781_25), (0.0, 1.0)),
    ] {
        for scale in [1.0, 2.0] {
            let (x, y) = PixelGrid::new(PIXEL, scale).shadow_offset(offset);
            assert_eq!((x * scale, y * scale), pixels, "{offset:?} at {scale}");
        }
    }
}
