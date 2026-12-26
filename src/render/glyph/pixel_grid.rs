//! Whole screen pixels for the origin of drawn text (answer 286 d).

use iced::{Point, Rectangle};

use crate::render::font::LineRule;
use crate::render::indented_wrap::line_x;
use crate::widget::TextJustify;

/// A value this close to a whole pixel is that pixel, so that a rounding error
/// of a layout does not move text by a pixel. The size is our choice: what
/// native does with such an error is UNKNOWN.
const PIXEL_TOLERANCE: f32 = 1.0 / 256.0;

/// How text of one line rule is placed on the pixels of an atlas.
#[derive(Clone, Copy)]
pub(super) struct PixelGrid {
    raster_scale: f32,
    /// False for exact text, as after `SetSmoothScaling(true)`.
    whole: bool,
}

impl PixelGrid {
    pub(super) fn new(rule: LineRule, raster_scale: f32) -> Self {
        Self {
            raster_scale,
            whole: matches!(rule, LineRule::Pixel { .. }),
        }
    }

    /// `pixels` screen pixels in layout units.
    pub(super) fn units(self, pixels: f32) -> f32 {
        pixels / self.raster_scale
    }

    /// How far the shadow of a text is drawn from it, in layout units, for the
    /// numbers of `SetShadowOffset`. They are screen pixels at every scale, each
    /// rounded down with y pointing up; layout y points down (answer 289).
    pub(super) fn shadow_offset(self, (x, y): (f32, f32)) -> (f32, f32) {
        (self.units(x.floor()), self.units(-y.floor()))
    }

    /// `value` layout units in pixels, on the nearest one, half away from zero.
    pub(super) fn nearest_pixel(self, value: f32) -> f32 {
        self.pixels(value, f32::round)
    }

    fn pixels(self, value: f32, round: impl Fn(f32) -> f32) -> f32 {
        let pixels = value * self.raster_scale;
        if self.whole { round(pixels) } else { pixels }
    }

    /// `x` layout units on the nearest pixel, for text that continues a line.
    pub(super) fn nearest(self, x: f32) -> f32 {
        self.units(self.nearest_pixel(x))
    }

    /// The top of a text block at `top`, which grows downwards.
    pub(super) fn block_top(self, top: f32) -> f32 {
        self.units(self.pixels(top, |y| (y - PIXEL_TOLERANCE).ceil()))
    }

    /// Where a line of `line_width` starts in `bounds`: the left, center or
    /// right is rounded down once for the text, the offset of the line from it
    /// to the nearest pixel.
    pub(super) fn line_start(
        self,
        bounds: Rectangle,
        justify_h: TextJustify,
        line_width: f32,
        indent: f32,
    ) -> f32 {
        let (anchor, offset) = line_x(justify_h, bounds.width, line_width, indent);
        let anchor = self.pixels(bounds.x + anchor, |x| (x + PIXEL_TOLERANCE).floor());
        self.units(anchor + self.nearest_pixel(offset))
    }

    /// `bounds` with the sides between which this grid places a line as wide
    /// as `bounds`.
    pub(super) fn sides(self, bounds: Rectangle, justify_h: TextJustify) -> Rectangle {
        if !self.whole {
            return bounds;
        }
        let x = self.line_start(bounds, justify_h, bounds.width, 0.0);
        let width = (bounds.width * self.raster_scale - PIXEL_TOLERANCE).ceil();
        Rectangle {
            x,
            width: self.units(width),
            ..bounds
        }
    }

    /// The top left of a glyph bitmap in the line whose pen starts at `line`.
    pub(super) fn glyph_corner(self, line: Point, glyph: (i32, i32), bearing: (i32, i32)) -> Point {
        let x = self.nearest_pixel(line.x) + (glyph.0 + bearing.0) as f32;
        let y = self.nearest_pixel(line.y) + (glyph.1 - bearing.1) as f32;
        Point::new(self.units(x), self.units(y))
    }

    /// The bitmap of `glyph` and its pixel in the line. On whole pixels every
    /// glyph starts on one, so one bitmap serves each position.
    pub(super) fn place_glyph(
        self,
        glyph: &cosmic_text::LayoutGlyph,
    ) -> cosmic_text::PhysicalGlyph {
        let mut placed = glyph.physical((0.0, 0.0), self.raster_scale);
        if self.whole {
            let x = glyph.x + glyph.font_size * glyph.x_offset;
            placed.x = self.nearest_pixel(x) as i32;
            placed.cache_key.x_bin = cosmic_text::SubpixelBin::Zero;
        }
        placed
    }
}

#[cfg(test)]
#[path = "pixel_grid_tests.rs"]
mod tests;
