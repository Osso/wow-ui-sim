//! The steps of `kern.ttf`: 7.4 px for `A`, 7 px for `V` and 3 px for a space at
//! 10 px, with the pairs AA +0.9, AV -0.6 and VA -1.2 px. The end width of
//! both letters is 8 and 7 px (answers 214, 289 and 291).

use super::*;
use crate::render::editbox_layout::{
    EditBoxLayoutRequest, SelectionRect, prepare_editbox_layout, selection_rects,
};
use crate::render::single_line::{fitted_extent, widest_line_width};
use crate::widget::TextJustify;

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
    let data = include_bytes!("../../tests/fixtures/overhang_font/kern.ttf");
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

/// Sizes where the edge of the picture is near a whole pixel. The
/// widths are those of FreeType.
#[cfg(feature = "casc")]
#[test]
fn the_end_width_rounds_the_outline_as_freetype() {
    if asset_resolver::wow_install_path().is_none() {
        eprintln!("Skipping the end widths of the game fonts: no WoW install");
        return;
    }
    let mut fonts = WowFontSystem::new();
    for (path, family, letter, size, width) in [
        ("Fonts\\ARIALN.TTF", "Arial Narrow", "A", 8.0, 6.0),
        ("Fonts\\MORPHEUS.TTF", "Morpheus", "W", 45.0, 50.0),
    ] {
        assert_eq!(fonts.family_name(Some(path)), Some(family), "{path}");
        let face = TextFace {
            path: Some(path),
            ..plain(size, PIXEL)
        };
        assert_near(fonts.measure_text_width(letter, &face), width, path);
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

/// `A` takes 8 px, a space 4 and one at the end of the text 3; a line keeps the space at
/// its end, also when it is then wider than the region (answer 471). The icon is 5 * 10 / 11.2 =
/// 4.464 px wide (answer 417).
#[test]
fn a_measured_line_has_the_space_at_its_break() {
    let mut fonts = fonts();
    let face = plain(10.0, PIXEL);
    for (text, region, width, lines) in [
        ("A A", 19.0, 12.0, 2),
        ("AA A", 16.0, 20.0, 2),
        ("AA\nA A", 19.0, 16.0, 3),
        // The last word is itself broken.
        ("AA AAAA", 20.0, 20.0, 3),
        ("AA AAAA", 17.0, 20.0, 3),
        ("AA ", 17.0, 19.0, 1),
        ("|T133784:5|tA A", 24.0, 16.464, 2),
        ("|T133784:5|tAAAA", 20.0, 16.0, 3),
        ("A|T133784:5|t AAAA A", 20.0, 20.0, 4),
    ] {
        let markup = text.contains('|').then_some(text);
        let wrap = (region, Wrap::WordOrGlyph);
        let found = fitted_extent(&mut fonts, (text, markup), &face, wrap);
        let context = format!("{text:?} in {region}");
        assert_near(found.0, width, &context);
        assert_eq!(found.1, lines, "{context}");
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

/// The x of the caret after `cursor_scalar` letters in a box 101 px wide.
fn caret_x(
    face: TextFace<'_>,
    (text, cursor_scalar): (&str, usize),
    justify_h: TextJustify,
) -> f32 {
    let request = EditBoxLayoutRequest {
        text,
        face,
        content_width: 101.0,
        content_height: 40.0,
        word_wrap: false,
        line_spacing: 0.0,
        justify_h,
        justify_v: TextJustify::Left,
        cursor_scalar,
    };
    let layout = prepare_editbox_layout(&mut fonts(), request, false).unwrap();
    layout.cursor.unwrap().0
}

/// `x` and width of each rectangle behind `selected` in a box 101 px wide.
fn selection_spans(
    face: TextFace<'_>,
    text: &str,
    selected: std::ops::Range<usize>,
    justify_h: TextJustify,
) -> Vec<(f32, f32)> {
    let mut fonts = fonts();
    let line_spacing = 2.0;
    let request = || EditBoxLayoutRequest {
        text,
        face,
        content_width: 101.0,
        content_height: 60.0,
        word_wrap: false,
        line_spacing,
        justify_h,
        justify_v: TextJustify::Left,
        cursor_scalar: 0,
    };
    let layout = prepare_editbox_layout(&mut fonts, request(), false).unwrap();
    let step = layout.cursor.unwrap().2 + line_spacing;
    let rects: Vec<SelectionRect> =
        selection_rects(&mut fonts, &request(), &layout.buffer, selected).unwrap();
    for (rect, next) in rects.iter().zip(rects.iter().skip(1)) {
        assert_near(
            next.y - rect.y,
            step,
            "the lines have no space between them",
        );
    }
    for rect in &rects {
        assert_near(rect.height, step, "height");
    }
    rects.iter().map(|rect| (rect.x, rect.width)).collect()
}

/// One rectangle for each line; a line of which only the newline is selected has the
/// width of a space (answers 289 and 495).
#[test]
fn a_selection_has_the_measured_place_and_width_on_each_line() {
    let spans = |selected| {
        let face = plain(10.0, PIXEL);
        selection_spans(face, "AV\n\nAV", selected, TextJustify::Left)
    };
    assert_eq!(spans(0..2), [(0.0, 15.0)]);
    assert_eq!(spans(1..2), [(8.0, 7.0)]);
    assert_eq!(spans(1..5), [(8.0, 7.0), (0.0, 3.0), (0.0, 8.0)]);
    assert_eq!(spans(2..3), [(15.0, 3.0)]);
    assert_eq!(spans(3..4), [(0.0, 3.0)]);
    let right = selection_spans(plain(10.0, PIXEL), "AV", 1..2, TextJustify::Right);
    assert_eq!(right, [(94.0, 7.0)]);
}

/// The room of the outline is in the text before the selection and in the selected
/// part, because each is measured alone (answer 444).
#[test]
fn an_outline_widens_the_selection_and_moves_it_after_a_letter() {
    let face = face(10.0, PIXEL, TextOutline::Outline);
    let spans = |selected| selection_spans(face, "AV", selected, TextJustify::Left);
    let [(start, all)] = spans(0..2)[..] else {
        panic!("one line");
    };
    let [(left, part)] = spans(1..2)[..] else {
        panic!("one line");
    };
    assert_near(start, 0.0, "at the start of the line");
    assert_near(left + part, all + face.line_start(), "end of the line");
}

/// The letter before the caret has its step if a letter follows, else its end width
/// (answer 304).
#[test]
fn the_caret_stands_after_a_step_or_an_end_width() {
    let caret = |text, cursor, justify_h| caret_x(plain(10.0, PIXEL), (text, cursor), justify_h);
    for (text, x) in [("AV ", 19.0), ("AV A", 20.0), ("AV \nA", 19.0)] {
        assert_near(caret(text, 3, TextJustify::Left), x, text);
    }
    // 3 px after the cursor; and 16 px before it on a line of 19 px.
    assert_near(caret("AV ", 2, TextJustify::Right), 98.0, "right");
    assert_near(caret("AV ", 2, TextJustify::Center), 57.0, "center");
}

/// The outline and the shadow move the caret by their room, but not at the start of
/// a line (answer 444).
#[test]
fn an_outline_and_a_shadow_move_the_caret_after_a_letter() {
    // The step of `A` is 8 px, with a thick outline 9 px.
    for (outline, shadow_room, x) in [
        (TextOutline::None, 1, 8.0 + 1.0),
        (TextOutline::Outline, 0, 8.0 + 2.0),
        (TextOutline::Outline, 1, 8.0 + 3.0),
        (TextOutline::ThickOutline, 0, 9.0 + 4.0),
        (TextOutline::ThickOutline, 1, 9.0 + 5.0),
    ] {
        let face = TextFace {
            shadow_room,
            ..face(10.0, PIXEL, outline)
        };
        for (cursor, x) in [(0, 0.0), (1, x)] {
            let context = format!("{outline:?}, shadow {shadow_room}, after {cursor}");
            let caret = caret_x(face, ("AV A", cursor), TextJustify::Left);
            assert_near(caret, x, &context);
        }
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

/// The example of answer 444: `Wowhead` in `GameFontNormal`.
#[cfg(feature = "casc")]
#[test]
fn a_game_font_has_the_native_width_with_a_shadow() {
    if asset_resolver::wow_install_path().is_none() {
        eprintln!("Skipping the width of a game font: no WoW install");
        return;
    }
    let mut fonts = WowFontSystem::new();
    for (shadow_room, width) in [(0, 63.0), (1, 64.0)] {
        let face = TextFace {
            path: Some("Fonts\\FRIZQT__.TTF"),
            shadow_room,
            ..plain(12.0, PIXEL)
        };
        assert_near(fonts.measure_text_width("Wowhead", &face), width, "Wowhead");
    }
}

/// A head of the PvP match table in `GameFontNormal`: `Current` with its space takes
/// 51 px and the shadow 1 (answer 471), and `Rating` is on the next line.
#[cfg(feature = "casc")]
#[test]
fn a_wrapped_head_in_a_game_font_has_the_native_width() {
    if asset_resolver::wow_install_path().is_none() {
        eprintln!("Skipping the wrapped width of a game font: no WoW install");
        return;
    }
    let mut fonts = WowFontSystem::new();
    let face = TextFace {
        path: Some("Fonts\\FRIZQT__.TTF"),
        shadow_room: 1,
        ..plain(12.0, PIXEL)
    };
    for (markup, width) in [
        (None, 52.0),
        // 12 * 12 / 11.2 = 12.857 px (answer 417).
        (Some("|T133784:12|tCurrent Rating"), 12.857 + 52.0),
    ] {
        let text = ("Current Rating", markup);
        let found = fitted_extent(&mut fonts, text, &face, (85.0, Wrap::WordOrGlyph));
        assert_near(found.0, width, &format!("{markup:?}"));
        assert_eq!(found.1, 2, "{markup:?}");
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

/// The region holds the first part and one letter more, so only a break at the end
/// of that part gives this second line.
#[test]
fn plain_text_and_text_with_icons_break_at_the_same_letter() {
    let mut fonts = fonts();
    let face = plain(10.0, PIXEL);
    for (first, second) in [
        ("AA/", "AAA"),
        ("AA-", "AAA"),
        ("AA;", "AAA"),
        // A system font draws `"` and `(`: with one letter only, the second line fits
        // whatever their widths are.
        ("A\" ", "(A"),
    ] {
        let text = format!("{first}{second}");
        let more = &second[..1];
        let region = fonts.measure_text_advance((&format!("{first}{more}"), Some('A')), &face);
        let starts = fonts.measure_wrap_starts(&text, &face, region);
        assert_eq!(starts, [0, first.len()], "{text}");
        let markup = format!("{text}|T133784:1|t");
        let wrap = (region, Wrap::WordOrGlyph);
        let lines = fitted_extent(&mut fonts, ("", Some(&markup)), &face, wrap).1;
        assert_eq!(lines, 2, "{markup}");
    }
}
