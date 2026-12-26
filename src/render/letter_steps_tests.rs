//! The steps of `kern.ttf`: 7.4 px for `A`, 7 px for `V` and 3 px for a space at
//! 10 px, with the pairs AA +0.9, AV -0.6 and VA -1.2 px. The end width of
//! both letters is 8 and 7 px (answers 214, 289 and 291).

use super::*;

const PIXEL: LineRule = LineRule::Pixel { px_per_unit: 1.0 };

fn fonts() -> WowFontSystem {
    let mut fonts = WowFontSystem::new_without_casc();
    let data = include_bytes!("../../tests/fixtures/overhang_font/kern.ttf");
    assert!(fonts.register_font("Fonts\\Kern.ttf", data.to_vec()));
    fonts
}

fn face(size: f32, rule: LineRule, outline: TextOutline) -> TextFace<'static> {
    TextFace {
        path: Some("Fonts\\Kern.ttf"),
        size,
        outline,
        rule,
    }
}

fn plain(size: f32, rule: LineRule) -> TextFace<'static> {
    face(size, rule, TextOutline::None)
}

fn assert_near(actual: f32, expected: f32, context: &str) {
    assert!(
        (actual - expected).abs() < 0.001,
        "{context}: {actual}, expected {expected}"
    );
}

#[test]
fn a_step_is_the_cut_advance_and_one_with_negative_kerning() {
    let mut fonts = fonts();
    let face = plain(10.0, PIXEL);
    for (letter, next, step) in [
        ("A", ' ', 8.0), // 7.4
        ("V", ' ', 8.0), // 7.0
        ("A", 'A', 8.0), // 7.4 + 0.9
        ("A", 'V', 8.0), // 7.4 - 0.6
        ("V", 'A', 7.0), // 7.0 - 1.2
        (" ", 'A', 4.0), // 3.0
    ] {
        let width = fonts.measure_text_advance((letter, Some(next)), &face);
        assert_near(width, step, &format!("{letter:?} before {next:?}"));
    }
}

#[test]
fn the_last_letter_has_its_end_width() {
    let mut fonts = fonts();
    let face = plain(10.0, PIXEL);
    for (text, width) in [("A", 8.0), ("V", 7.0), ("AV", 15.0), ("VA", 15.0)] {
        assert_near(fonts.measure_text_width(text, &face), width, text);
    }
}

#[test]
fn an_outline_adds_its_room_at_both_ends() {
    let mut fonts = fonts();
    for (outline, width) in [
        (TextOutline::Outline, 15.0 + 4.0),
        (TextOutline::ThickOutline, 15.0 + 8.0 + 1.0),
    ] {
        let face = face(10.0, PIXEL, outline);
        let context = format!("{outline:?}");
        assert_near(fonts.measure_text_width("AV", &face), width, &context);
    }
}

#[test]
fn scaled_text_rounds_each_step_only_when_drawn() {
    let mut fonts = fonts();
    let (px_per_unit, face_ratio) = (1.0, 1.0);
    let smooth = |drawn| LineRule::Smooth {
        px_per_unit,
        face_ratio,
        drawn,
    };
    // The face has 10 px, the text 10.4.
    for (rule, step) in [(smooth(true), 8.0), (smooth(false), 8.32)] {
        let width = fonts.measure_text_advance(("A", Some('V')), &plain(10.4, rule));
        assert_near(width, step, &format!("{rule:?}"));
    }
}

/// `SetTextHeight` keeps the face: 13 px text of the steps of 10 px (answers 288
/// and 289).
#[test]
fn text_of_another_height_scales_the_steps_of_its_face() {
    let mut fonts = fonts();
    let (px_per_unit, face_ratio) = (1.0, 10.0 / 13.0);
    let drawn = LineRule::Scaled {
        px_per_unit,
        face_ratio,
    };
    let measured = LineRule::Exact {
        px_per_unit,
        face_ratio,
    };
    // 8 * 1.3 and 7 * 1.3.
    for (rule, [av, va]) in [(drawn, [10.0, 9.0]), (measured, [10.4, 9.1])] {
        let face = plain(13.0, rule);
        for (letter, next, step) in [("A", 'V', av), ("V", 'A', va)] {
            let width = fonts.measure_text_advance((letter, Some(next)), &face);
            assert_near(width, step, &format!("{rule:?} {letter}"));
        }
    }
}

#[test]
fn a_width_is_in_the_units_of_the_font_size() {
    let mut fonts = fonts();
    let rule = LineRule::Pixel { px_per_unit: 2.0 };
    assert_near(fonts.measure_text_width("AV", &plain(5.0, rule)), 7.5, "AV");
}

/// The caret and the drawn letters both stand on the steps before them.
#[test]
fn each_letter_starts_after_the_steps_before_it() {
    let mut fonts = fonts();
    let limits = ShapeLimits::wrapped(None);
    let buffer = fonts
        .shape_text(("AVA A", None), &plain(10.0, PIXEL), limits)
        .unwrap();
    let run = buffer.layout_runs().next().unwrap();
    let starts: Vec<f32> = run.glyphs.iter().map(|glyph| glyph.x).collect();
    let steps = [0.0, 8.0, 15.0, 23.0, 27.0];
    assert_eq!(starts.len(), steps.len());
    for (start, step) in starts.into_iter().zip(steps) {
        assert_near(start, step, "letter start");
    }
    assert_near(run.line_w, 35.0, "line width");
}

/// `A A` takes 8 + 4 + 8 px. The region is rounded up to a pixel.
#[test]
fn a_line_as_wide_as_its_region_does_not_wrap() {
    let mut fonts = fonts();
    let face = plain(10.0, PIXEL);
    for (width, lines) in [(20.0, 1), (19.2, 1), (19.0, 2)] {
        let (_, count) = fonts.line_extent("A A", &face, (Some(width), false));
        assert_eq!(count, lines, "{width}");
    }
}

/// A newline ends its line with the end width; the next line starts again.
#[test]
fn every_paragraph_ends_with_an_end_width() {
    let mut fonts = fonts();
    let limits = ShapeLimits::wrapped(None);
    let buffer = fonts
        .shape_text(("V\nVA\n", None), &plain(10.0, PIXEL), limits)
        .unwrap();
    let widths: Vec<f32> = buffer.layout_runs().map(|run| run.line_w).collect();
    assert_eq!(widths.len(), 3);
    for (width, expected) in widths.into_iter().zip([7.0, 15.0, 0.0]) {
        assert_near(width, expected, "paragraph");
    }
}
