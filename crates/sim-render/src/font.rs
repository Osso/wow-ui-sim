//! Profile-independent font measurement arithmetic.
use std::hash::{Hash, Hasher};

/// The limits of the pixel height of a font face (answer 211).
const MIN_FACE_PIXELS: f32 = 2.0;
const MAX_FACE_PIXELS: f32 = 256.0;

/// How the lines and letters of a text follow its font size. `px_per_unit` is
/// the screen pixels per unit of the font size, `face_ratio` the size that the
/// face is loaded in per font size: not 1 after a changed `SetTextHeight`, which
/// keeps the face (answer 288).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum LineRule {
    /// A line is the face height, a whole number of screen pixels.
    Pixel { px_per_unit: f32 },
    /// As `Pixel`, for drawn text that is scaled from its face after a changed
    /// `SetTextHeight`: the limits of a face do not apply.
    Scaled { px_per_unit: f32, face_ratio: f64 },
    /// Measures such text: the font size and the spacing as given, without
    /// rounding, and the letters of `Scaled`.
    Exact { px_per_unit: f32, face_ratio: f64 },
    /// Smooth scaling: nothing follows whole pixels but the steps of the
    /// letters, and those only when `drawn`.
    Smooth {
        px_per_unit: f32,
        face_ratio: f64,
        drawn: bool,
    },
}

impl LineRule {
    pub fn px_per_unit(self) -> f32 {
        match self {
            Self::Pixel { px_per_unit }
            | Self::Scaled { px_per_unit, .. }
            | Self::Exact { px_per_unit, .. }
            | Self::Smooth { px_per_unit, .. } => px_per_unit,
        }
    }

    fn face_ratio(self) -> f64 {
        match self {
            Self::Pixel { .. } => 1.0,
            Self::Scaled { face_ratio, .. }
            | Self::Exact { face_ratio, .. }
            | Self::Smooth { face_ratio, .. } => face_ratio,
        }
    }
}

impl Hash for LineRule {
    fn hash<H: Hasher>(&self, state: &mut H) {
        std::mem::discriminant(self).hash(state);
        self.px_per_unit().to_bits().hash(state);
        self.face_ratio().to_bits().hash(state);
        matches!(self, Self::Smooth { drawn: true, .. }).hash(state);
    }
}

/// The height of a font in screen pixels: of its face, a whole number, and of
/// the text that is scaled from the face.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FontPixels {
    pub face: f32,
    pub drawn: f32,
}

/// The pixels of a font of `size`; none without a positive size (answers 211
/// and 214).
pub fn font_pixels(size: f32, rule: LineRule) -> Option<FontPixels> {
    let exact = size * rule.px_per_unit();
    if !exact.is_finite() || size <= 0.0 || exact <= 0.0 {
        return None;
    }
    let whole = (exact + 0.5).floor();
    // In f64: a face of exactly half a pixel must not lose its half to the ratio.
    let loaded = f64::from(size) * rule.face_ratio() * f64::from(rule.px_per_unit());
    let face = (loaded as f32 + 0.5).floor();
    let face = face.clamp(MIN_FACE_PIXELS, MAX_FACE_PIXELS);
    let drawn = match rule {
        LineRule::Pixel { .. } => face,
        // A shaped line needs a height.
        LineRule::Scaled { .. } | LineRule::Exact { .. } => whole.max(1.0),
        LineRule::Smooth { .. } => exact,
    };
    Some(FontPixels { face, drawn })
}

/// The height of a line and the space between two lines, in the units of the
/// font size.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LineMetrics {
    pub height: f32,
    pub spacing: f32,
}

/// The line metrics of a font of `size`; none without a positive size.
pub fn line_metrics(size: f32, spacing: f32, rule: LineRule) -> Option<LineMetrics> {
    let pixels = font_pixels(size, rule)?;
    Some(match rule {
        LineRule::Exact { .. } | LineRule::Smooth { .. } => LineMetrics {
            height: size,
            spacing,
        },
        LineRule::Pixel { px_per_unit } | LineRule::Scaled { px_per_unit, .. } => LineMetrics {
            height: pixels.drawn / px_per_unit,
            spacing: ceil_to_pixel(spacing, px_per_unit),
        },
    })
}

/// [`line_metrics`] without the spacing.
pub fn line_height(size: f32, rule: LineRule) -> Option<f32> {
    line_metrics(size, 0.0, rule).map(|metrics| metrics.height)
}

/// The baseline below the top of a line of `line_height`: the share of the
/// ascender in the ascender and descender of the face, rounded to a pixel,
/// without a line gap (answer 213). INFERRED: not rounded in exact mode.
pub fn baseline_offset(line_height: f32, ascender_share: f32, rule: LineRule) -> f32 {
    match rule {
        LineRule::Exact { .. } | LineRule::Smooth { .. } => line_height * ascender_share,
        LineRule::Pixel { px_per_unit } | LineRule::Scaled { px_per_unit, .. } => {
            (line_height * px_per_unit * ascender_share + 0.5).floor() / px_per_unit
        }
    }
}

/// The slot pitch of a native MessageFrame: the height and the spacing of its
/// font, each rounded up to a pixel (answer 213).
pub fn message_slot_pitch(height: f32, spacing: f32, px_per_unit: f32) -> f32 {
    ceil_to_pixel(height, px_per_unit) + ceil_to_pixel(spacing, px_per_unit)
}

/// `value` units rounded up to a whole number of screen pixels.
pub fn ceil_to_pixel(value: f32, px_per_unit: f32) -> f32 {
    (value * px_per_unit + 0.99995).floor() / px_per_unit
}

pub fn spaced_text_height(base_height: f32, line_count: usize, spacing: f32) -> f32 {
    base_height + line_count.saturating_sub(1) as f32 * spacing
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_pixel_line_is_the_rounded_face_height_within_its_limits() {
        let at = |size, px_per_unit| line_height(size, LineRule::Pixel { px_per_unit });
        assert_eq!(at(12.0, 1.0), Some(12.0));
        assert_eq!(at(12.0, 1.40625), Some(17.0 / 1.40625));
        assert_eq!(at(12.0, 1.875), Some(23.0 / 1.875));
        assert_eq!(at(1.0, 1.0), Some(2.0));
        assert_eq!(at(300.0, 1.0), Some(256.0));
        assert_eq!(at(0.0, 1.0), None);
    }

    #[test]
    fn pixel_spacing_rounds_up_and_exact_keeps_both_values() {
        let pixel = line_metrics(12.0, 1.2, LineRule::Pixel { px_per_unit: 1.0 }).unwrap();
        assert_eq!((pixel.height, pixel.spacing), (12.0, 2.0));
        let (px_per_unit, face_ratio) = (1.0, 1.0);
        let rule = LineRule::Scaled {
            px_per_unit,
            face_ratio,
        };
        let scaled = |size| line_metrics(size, 1.2, rule).unwrap();
        assert_eq!((scaled(13.2).height, scaled(13.2).spacing), (13.0, 2.0));
        assert_eq!(scaled(300.0).height, 300.0);
        let rule = LineRule::Exact {
            px_per_unit,
            face_ratio,
        };
        let exact = line_metrics(13.2, 1.2, rule).unwrap();
        assert_eq!((exact.height, exact.spacing), (13.2, 1.2));
    }

    #[test]
    fn only_smooth_text_is_scaled_to_a_part_of_a_pixel() {
        let (px_per_unit, face_ratio) = (1.0, 10.0 / 13.2);
        let at = |rule| font_pixels(13.2, rule).map(|pixels| (pixels.face, pixels.drawn));
        assert_eq!(at(LineRule::Pixel { px_per_unit }), Some((13.0, 13.0)));
        let scaled = LineRule::Scaled {
            px_per_unit,
            face_ratio,
        };
        assert_eq!(at(scaled), Some((10.0, 13.0)));
        let exact = LineRule::Exact {
            px_per_unit,
            face_ratio,
        };
        assert_eq!(at(exact), Some((10.0, 13.0)));
        let drawn = true;
        let smooth = LineRule::Smooth {
            px_per_unit,
            face_ratio,
            drawn,
        };
        assert_eq!(at(smooth), Some((10.0, 13.2)));
    }

    #[test]
    fn a_kept_face_of_half_a_pixel_still_rounds_up() {
        // 12 units are 22.5 pixels on a screen 1440 pixels high.
        for height in [13.0, 13.2, 17.7, 30.1_f32] {
            let rule = LineRule::Scaled {
                px_per_unit: 1.875,
                face_ratio: 12.0 / f64::from(height),
            };
            assert_eq!(font_pixels(height, rule).unwrap().face, 23.0, "{height}");
        }
    }
}
