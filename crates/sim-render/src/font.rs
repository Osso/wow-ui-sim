//! Profile-independent font measurement arithmetic.
use std::hash::{Hash, Hasher};

/// The limits of the pixel height of a font face (answer 211).
const MIN_FACE_PIXELS: f32 = 2.0;
const MAX_FACE_PIXELS: f32 = 256.0;

/// How the height of a line follows the font size.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum LineRule {
    /// A line is the face height, a whole number of screen pixels.
    /// `px_per_unit` is the screen pixels per unit of the font size.
    Pixel { px_per_unit: f32 },
    /// As `Pixel`, for text that is scaled from its face after a changed
    /// `SetTextHeight`: the limits of a face do not apply.
    Scaled { px_per_unit: f32 },
    /// The font size and the spacing as given, without rounding.
    Exact,
}

impl LineRule {
    pub fn new(exact: bool, px_per_unit: f32) -> Self {
        if exact {
            Self::Exact
        } else {
            Self::Pixel { px_per_unit }
        }
    }
}

impl Hash for LineRule {
    fn hash<H: Hasher>(&self, state: &mut H) {
        std::mem::discriminant(self).hash(state);
        if let Self::Pixel { px_per_unit } | Self::Scaled { px_per_unit } = self {
            px_per_unit.to_bits().hash(state);
        }
    }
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
    if !size.is_finite() || size <= 0.0 {
        return None;
    }
    match rule {
        LineRule::Exact => Some(LineMetrics {
            height: size,
            spacing,
        }),
        LineRule::Pixel { px_per_unit } => {
            let limits = (MIN_FACE_PIXELS, MAX_FACE_PIXELS);
            pixel_metrics(size, spacing, px_per_unit, limits)
        }
        LineRule::Scaled { px_per_unit } => {
            // A shaped line needs a height.
            pixel_metrics(size, spacing, px_per_unit, (1.0, f32::INFINITY))
        }
    }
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
        LineRule::Exact => line_height * ascender_share,
        LineRule::Pixel { px_per_unit } | LineRule::Scaled { px_per_unit } => {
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

fn pixel_metrics(
    size: f32,
    spacing: f32,
    px_per_unit: f32,
    (min, max): (f32, f32),
) -> Option<LineMetrics> {
    if !px_per_unit.is_finite() || px_per_unit <= 0.0 {
        return None;
    }
    let line = (size * px_per_unit + 0.5).floor();
    Some(LineMetrics {
        height: line.clamp(min, max) / px_per_unit,
        spacing: ceil_to_pixel(spacing, px_per_unit),
    })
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
        let scaled = |size| line_metrics(size, 1.2, LineRule::Scaled { px_per_unit: 1.0 }).unwrap();
        assert_eq!((scaled(13.2).height, scaled(13.2).spacing), (13.0, 2.0));
        assert_eq!(scaled(300.0).height, 300.0);
        let exact = line_metrics(13.2, 1.2, LineRule::Exact).unwrap();
        assert_eq!((exact.height, exact.spacing), (13.2, 1.2));
    }
}
