//! The steps of `kern.ttf`: 7.4 px for `A`, 7 px for `V` and 3 px for a space at
//! 10 px, with the pairs AA +0.9, AV -0.6 and VA -1.2 px. The end width of
//! both letters is 8 and 7 px (answers 214, 289 and 291).

use super::*;
use crate::render::single_line::widest_line_width;

const PIXEL: LineRule = LineRule::Pixel { px_per_unit: 1.0 };

fn fonts() -> WowFontSystem {
    let mut fonts = WowFontSystem::new_without_casc();
    let data = include_bytes!("../../../../tests/fixtures/overhang_font/kern.ttf");
    assert!(fonts.register_font("Fonts\\Kern.ttf", data.to_vec()));
    fonts
}

fn face(size: f32, rule: LineRule, outline: TextOutline) -> TextFace<'static> {
    TextFace {
        path: Some("Fonts\\Kern.ttf"),
        size,
        outline,
        shadow_room: 0,
        rule,
        window: WindowShape::STANDARD,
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
fn a_font_registered_after_a_measurement_is_used() {
    let mut fonts = WowFontSystem::new_without_casc();
    let face = plain(10.0, PIXEL);
    let kern = Attrs::new().family(cosmic_text::Family::Name("Test Kern"));
    let before = fonts.measure_text_width("AVAVAV", &face);
    assert_eq!(fonts.face_id(&kern), None);
    let data = include_bytes!("../../../../tests/fixtures/overhang_font/kern.ttf");
    assert!(fonts.register_font("Fonts\\Kern.ttf", data.to_vec()));
    let width = fonts.measure_text_width("AVAVAV", &face);
    assert_ne!(width, before, "the default font has another width");
    assert_near(width, 8.0 + 7.0 + 8.0 + 7.0 + 8.0 + 7.0, "AVAVAV");
    assert!(fonts.face_id(&kern).is_some());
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

/// The region is 20 or 17 px wide, `A` takes 8 px and a space 4. A word wider than
/// the region breaks, and the space before it does not count (answer 291). The
/// widest line as the region gives the same lines again.
#[test]
fn a_space_before_a_broken_word_does_not_count() {
    let mut fonts = fonts();
    let face = plain(10.0, PIXEL);
    for (text, region, width, lines) in [
        ("AA AAAA", 20.0, 16.0, 3),
        ("AA AAAA", 17.0, 16.0, 3),
        ("AAAA A A", 20.0, 20.0, 3),
        ("AAAA A A", 17.0, 16.0, 4),
        ("AA ", 20.0, 19.0, 1),
        ("AA ", 17.0, 16.0, 1),
    ] {
        let context = format!("{text:?} in {region}");
        let (widest, count) = fonts.line_extent(text, &face, (Some(region), true));
        assert_near(widest, width, &context);
        assert_eq!(count, lines, "{context}");
        let (_, again) = fonts.line_extent(text, &face, (Some(widest), true));
        assert_eq!(again, lines, "{context}, at its own width");
    }
}

/// `IsTruncated` finds a word that leaves the region, so its measure keeps the word whole.
#[test]
fn the_widest_line_keeps_a_wide_word_beside_an_icon_whole() {
    let markup = Some("|T133784:5|tAAAA A");
    let face = plain(10.0, PIXEL);
    let widest = widest_line_width(&mut fonts(), ("", markup), &face, Some(20.0));
    assert_near(widest, 32.0, "AAAA");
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

/// The end width of a space is 10 / 4 px, rounded up; its step is 4 px (answer 304).
#[test]
fn a_space_at_the_end_has_a_quarter_of_the_face() {
    let mut fonts = fonts();
    for (text, width) in [
        ("AV ", 8.0 + 8.0 + 3.0),
        ("AV  ", 8.0 + 8.0 + 4.0 + 3.0),
        (" ", 3.0),
        ("  ", 4.0 + 3.0),
        ("", 0.0),
    ] {
        assert_near(
            fonts.measure_text_width(text, &plain(10.0, PIXEL)),
            width,
            &format!("{text:?}"),
        );
    }
    for (outline, width) in [
        (TextOutline::Outline, 2.0 + 8.0 + 3.0 + 2.0),
        (TextOutline::ThickOutline, 4.0 + 9.0 + 3.0 + 4.0),
    ] {
        let face = face(10.0, PIXEL, outline);
        let context = format!("{outline:?}");
        assert_near(fonts.measure_text_width("A ", &face), width, &context);
    }
}

/// A later line starts with the step from the last letter before it; the room of the
/// outline is only in the first line (answer 304).
#[test]
fn a_later_line_adds_the_step_from_the_line_before() {
    let mut fonts = fonts();
    for (text, outline, width) in [
        ("A \nAV", TextOutline::None, 4.0 + 8.0 + 7.0),
        ("V\nAV", TextOutline::None, 7.0 + 8.0 + 7.0),
        ("AV \nV", TextOutline::None, 8.0 + 8.0 + 3.0),
        ("A\nAV", TextOutline::Outline, 8.0 + 8.0 + 9.0),
    ] {
        let face = face(10.0, PIXEL, outline);
        assert_near(
            fonts.measure_text_width(text, &face),
            width,
            &format!("{text:?}"),
        );
    }
}

/// The sum of the face pixels is scaled once: 10 px letters in 15 px text (answer 304).
#[test]
fn a_measured_width_scales_the_sum_with_its_end_and_outline() {
    let mut fonts = fonts();
    let rule = LineRule::Exact {
        px_per_unit: 1.0,
        face_ratio: 10.0 / 15.0,
    };
    for (outline, width) in [(TextOutline::None, 19.0), (TextOutline::Outline, 23.0)] {
        let face = face(15.0, rule, outline);
        let context = format!("{outline:?}");
        assert_near(
            fonts.measure_text_width("AV ", &face),
            width * 1.5,
            &context,
        );
    }
}

#[test]
fn a_shadow_to_the_right_takes_whole_pixels() {
    for (offset, room) in [
        ((1.0, -1.0), 1),
        ((0.5, 0.0), 1),
        ((1.2, 3.0), 2),
        ((0.0, -5.0), 0),
        ((-2.0, -2.0), 0),
    ] {
        assert_eq!(shadow_room(offset), room, "{offset:?}");
    }
}

/// `AV` takes 15 px and `V`, `AV` 7 and 22 px (answers 304 and 444).
#[test]
fn a_shadow_adds_its_room_before_the_first_line_of_a_measured_text() {
    let mut fonts = fonts();
    let exact = LineRule::Exact {
        px_per_unit: 1.0,
        face_ratio: 10.0 / 15.0,
    };
    let (none, outline) = (TextOutline::None, TextOutline::Outline);
    for (text, face, shadow_room, width) in [
        ("AV", face(10.0, PIXEL, none), 1, 16.0),
        ("AV", face(10.0, PIXEL, outline), 1, 19.0 + 1.0),
        ("V\nAV", face(10.0, PIXEL, none), 1, 22.0),
        ("V\nAV", face(10.0, PIXEL, none), 20, 27.0),
        ("AV", face(15.0, exact, none), 1, 16.0 * 1.5),
        ("", face(10.0, PIXEL, none), 1, 0.0),
    ] {
        let face = TextFace {
            shadow_room,
            ..face
        };
        let context = format!("{text:?}, {face:?}");
        assert_near(fonts.measure_text_width(text, &face), width, &context);
    }
}

/// `A A` takes 20 px; every line gives the shadow its room (answer 444).
#[test]
fn every_wrapped_line_gives_the_shadow_its_room() {
    let mut fonts = fonts();
    for (shadow_room, width, lines) in [(0, 20.0, 2), (1, 20.0, 4), (1, 21.0, 2)] {
        let face = TextFace {
            shadow_room,
            ..plain(10.0, PIXEL)
        };
        let (_, count) = fonts.line_extent("A A A A", &face, (Some(width), false));
        assert_eq!(count, lines, "{shadow_room} px of shadow in {width}");
    }
}

fn parts(text: &str) -> Vec<&str> {
    let mut start = 0;
    let ends = unicode_linebreak::linebreaks(text).map(|(end, _)| end);
    ends.map(|end| &text[std::mem::replace(&mut start, end)..end])
        .collect()
}

/// After a space, `-`, `;` and `/`, but not between `-` and `,` or `-` (answer 291).
#[test]
fn plain_text_breaks_where_the_client_breaks_it() {
    for (text, expected) in [
        ("Say \"Hi\" (now)", &["Say ", "\"Hi\" ", "(now)"][..]),
        ("Type /dance  now", &["Type ", "/", "dance  ", "now"]),
        ("1/2 a/b;c", &["1/", "2 ", "a/", "b;", "c"]),
        ("well-known -5", &["well-", "known ", "-", "5"]),
        ("a--b -, c-", &["a--", "b ", "-, ", "c-"]),
        ("no\u{a0}break", &["no\u{a0}break"]),
        ("why?no a\u{2014}b", &["why?no ", "a\u{2014}b"]),
        // East Asian text keeps the Unicode rules: no line starts with a full stop.
        (
            "\u{4f60}\u{597d}\u{3002}",
            &["\u{4f60}", "\u{597d}\u{3002}"],
        ),
    ] {
        assert_eq!(parts(text), expected, "{text}");
    }
}
