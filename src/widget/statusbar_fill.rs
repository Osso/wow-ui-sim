//! Where a StatusBar puts its fill texture: four corner offsets and the picture crop.
//!
//! VERIFIED on Retail, PTR, Forever and Mists (clean-room answer 448). Era, Anniversary and
//! Wrath follow the same rule as an assumption.

use super::AnchorPoint;

/// `Enum.StatusBarFillStyle` values.
pub const FILL_STANDARD: u8 = 0;
pub const FILL_STANDARD_NO_RANGE: u8 = 1;
pub const FILL_CENTER: u8 = 2;
pub const FILL_REVERSE: u8 = 3;

/// A range below this width has no fraction.
const MINIMUM_RANGE: f64 = 0.001;
/// Simulator choice: a float error below this does not add an empty unit.
const ROUNDING_SLACK: f64 = 1e-4;

/// How a bar lays out its fill, apart from its value.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FillLayout {
    pub width: f32,
    pub height: f32,
    pub style: u8,
    pub vertical: bool,
    pub rotated: bool,
}

/// The four points of a fill, each relative to the same point of the bar, and its picture.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FillGeometry {
    pub corners: [(AnchorPoint, f32, f32); 4],
    /// Upper left, lower left, upper right, lower right, as `SetTexCoord` takes them.
    pub tex_coords: [f32; 8],
}

/// The filled part of the range, 0 to 1.
pub fn fill_fraction(min: f64, max: f64, value: f64, style: u8) -> f64 {
    let range = max - min;
    if range < MINIMUM_RANGE {
        return if style == FILL_STANDARD_NO_RANGE {
            1.0
        } else {
            0.0
        };
    }
    ((value - min) / range).clamp(0.0, 1.0)
}

/// Corner offsets and texture coordinates of a fill that shows `fraction`.
pub fn fill_geometry(layout: FillLayout, fraction: f64) -> FillGeometry {
    let length = f64::from(if layout.vertical {
        layout.height
    } else {
        layout.width
    });
    let (start, end) = empty_ends(length, length * (1.0 - fraction), layout.style);
    let shown = if length > 0.0 {
        ((length - start - end) / length).max(0.0) as f32
    } else {
        0.0
    };
    FillGeometry {
        corners: corner_offsets(layout.vertical, start as f32, end as f32),
        tex_coords: cropped_picture(layout.vertical, layout.rotated, shown),
    }
}

/// The empty length at the start (left or bottom) and at the end (right or top) of the bar.
fn empty_ends(length: f64, empty: f64, style: u8) -> (f64, f64) {
    let whole = |units: f64| (units - ROUNDING_SLACK).ceil().max(0.0);
    match style {
        FILL_CENTER => {
            let side = whole(empty / 2.0).min(length / 2.0);
            (side, side)
        }
        FILL_REVERSE => (whole(empty).min(length), 0.0),
        _ => (0.0, whole(empty).min(length)),
    }
}

fn corner_offsets(vertical: bool, start: f32, end: f32) -> [(AnchorPoint, f32, f32); 4] {
    let (left, right, bottom, top) = if vertical {
        (0.0, 0.0, start, 0.0 - end)
    } else {
        (start, 0.0 - end, 0.0, 0.0)
    };
    [
        (AnchorPoint::TopLeft, left, top),
        (AnchorPoint::TopRight, right, top),
        (AnchorPoint::BottomLeft, left, bottom),
        (AnchorPoint::BottomRight, right, bottom),
    ]
}

/// Every style shows the left (or bottom) part of the picture; a rotated picture is cropped
/// along the bar.
fn cropped_picture(vertical: bool, rotated: bool, shown: f32) -> [f32; 8] {
    let rest = 1.0 - shown;
    match (rotated, vertical) {
        (false, false) => [0.0, 0.0, 0.0, 1.0, shown, 0.0, shown, 1.0],
        (false, true) => [0.0, rest, 0.0, 1.0, 1.0, rest, 1.0, 1.0],
        (true, false) => [0.0, 1.0, 1.0, 1.0, 0.0, rest, 1.0, rest],
        (true, true) => [shown, 0.0, 0.0, 0.0, shown, 1.0, 0.0, 1.0],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const BAR: FillLayout = FillLayout {
        width: 200.0,
        height: 20.0,
        style: FILL_STANDARD,
        vertical: false,
        rotated: false,
    };

    /// Left, right, bottom and top offsets of the fill.
    fn edges(layout: FillLayout, fraction: f64) -> [f32; 4] {
        let [top_left, top_right, bottom_left, bottom_right] =
            fill_geometry(layout, fraction).corners;
        assert_eq!((top_left.1, top_right.1), (bottom_left.1, bottom_right.1));
        assert_eq!((top_left.2, bottom_left.2), (top_right.2, bottom_right.2));
        [top_left.1, top_right.1, bottom_left.2, top_left.2]
    }

    #[test]
    fn each_style_leaves_its_own_side_empty() {
        for (style, horizontal, vertical) in [
            (FILL_STANDARD, [0.0, -100.0], [0.0, -10.0]),
            (FILL_STANDARD_NO_RANGE, [0.0, -100.0], [0.0, -10.0]),
            (FILL_CENTER, [50.0, -50.0], [5.0, -5.0]),
            (FILL_REVERSE, [100.0, 0.0], [10.0, 0.0]),
        ] {
            let layout = FillLayout { style, ..BAR };
            let [left, right] = horizontal;
            assert_eq!(edges(layout, 0.5), [left, right, 0.0, 0.0], "{style}");
            let layout = FillLayout {
                vertical: true,
                ..layout
            };
            let [bottom, top] = vertical;
            assert_eq!(edges(layout, 0.5), [0.0, 0.0, bottom, top], "{style}");
        }
    }

    #[test]
    fn the_empty_part_is_rounded_up_to_whole_units() {
        for (fraction, right) in [
            (0.0, -200.0),
            (0.001, -200.0),
            (0.333, -134.0),
            (0.7, -60.0),
            (0.999, -1.0),
            (1.0, 0.0),
        ] {
            assert_eq!(edges(BAR, fraction)[1], right, "{fraction}");
        }
        let center = FillLayout {
            style: FILL_CENTER,
            ..BAR
        };
        assert_eq!(edges(center, 0.333)[..2], [67.0, -67.0]);
    }

    #[test]
    fn the_empty_part_is_never_longer_than_the_bar() {
        let narrow = FillLayout { width: 10.5, ..BAR };
        assert_eq!(edges(narrow, 0.0)[1], -10.5);
        let unsized_bar = FillLayout { width: 0.0, ..BAR };
        assert_eq!(edges(unsized_bar, 0.5), [0.0; 4]);
    }

    #[test]
    fn the_picture_is_cropped_by_the_rounded_fraction() {
        let picture = |vertical, rotated, style, fraction| {
            let layout = FillLayout {
                height: 200.0,
                style,
                vertical,
                rotated,
                ..BAR
            };
            fill_geometry(layout, fraction).tex_coords
        };
        for style in [FILL_STANDARD, FILL_CENTER, FILL_REVERSE] {
            assert_eq!(
                picture(false, false, style, 0.25),
                [0.0, 0.0, 0.0, 1.0, 0.25, 0.0, 0.25, 1.0]
            );
            assert_eq!(
                picture(true, false, style, 0.25),
                [0.0, 0.75, 0.0, 1.0, 1.0, 0.75, 1.0, 1.0]
            );
        }
        assert_eq!(picture(false, false, FILL_STANDARD, 0.333)[4], 0.33);
        assert_eq!(
            picture(false, true, FILL_STANDARD, 0.25),
            [0.0, 1.0, 1.0, 1.0, 0.0, 0.75, 1.0, 0.75]
        );
        assert_eq!(
            picture(true, true, FILL_STANDARD, 0.25),
            [0.25, 0.0, 0.0, 0.0, 0.25, 1.0, 0.0, 1.0]
        );
    }

    #[test]
    fn a_bar_without_a_range_is_empty_except_for_the_no_range_style() {
        for (style, fraction) in [
            (FILL_STANDARD, 0.0),
            (FILL_STANDARD_NO_RANGE, 1.0),
            (FILL_CENTER, 0.0),
            (FILL_REVERSE, 0.0),
        ] {
            assert_eq!(fill_fraction(5.0, 5.0, 5.0, style), fraction, "{style}");
            assert_eq!(fill_fraction(0.0, 0.0009, 0.0009, style), fraction);
        }
        assert_eq!(fill_fraction(10.0, 20.0, 15.0, FILL_STANDARD), 0.5);
        assert_eq!(fill_fraction(10.0, 20.0, 25.0, FILL_STANDARD), 1.0);
    }
}
