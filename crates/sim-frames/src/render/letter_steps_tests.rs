//! The steps of `kern.ttf`: 7.4 px for `A`, 7 px for `V` and 3 px for a space at
//! 10 px, with the pairs AA +0.9, AV -0.6 and VA -1.2 px. The end width of
//! both letters is 8 and 7 px (answers 214, 289 and 291).

use super::*;
use crate::render::editbox_layout::{
    EditBoxLayoutRequest, SelectionRect, prepare_editbox_layout, selection_rects,
};
use crate::render::single_line::fitted_extent;
use crate::widget::TextJustify;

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

/// Sizes where the edge of the picture is near a whole pixel. The
/// widths are those of FreeType.
#[cfg(feature = "casc")]
#[test]
fn the_end_width_rounds_the_outline_as_freetype() {
    if !crate::texture::game_client_found() {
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

/// A step is a whole number of screen pixels, so at this UI scale the caret stands on a part of
/// a unit: at the end of the selected text before it.
#[test]
fn the_caret_keeps_a_part_of_a_unit() {
    let face = plain(10.0, LineRule::Pixel { px_per_unit: 1.7 });
    for letters in 1..=3 {
        let x = caret_x(face, ("AVA", letters), TextJustify::Left);
        let selected = selection_spans(face, "AVA", 0..letters, TextJustify::Left);
        assert_near(x, selected[0].0 + selected[0].1, "end of the selection");
        assert!(x.fract() > 0.01, "{letters} letters: {x}");
    }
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

/// The example of answer 444: `Wowhead` in `GameFontNormal`.
#[cfg(feature = "casc")]
#[test]
fn a_game_font_has_the_native_width_with_a_shadow() {
    if !crate::texture::game_client_found() {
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
    if !crate::texture::game_client_found() {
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
