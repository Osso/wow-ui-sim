use super::*;
use crate::font::{LineRule, WowFontSystem};
use crate::widget::TextOutline;
use cosmic_text::Wrap;

const KERN: &[u8] = include_bytes!("../../../../tests/fixtures/overhang_font/kern.ttf");

fn fonts() -> WowFontSystem {
    let mut fonts = WowFontSystem::new_without_casc();
    assert!(fonts.register_font("Fonts\\Kern.ttf", KERN.to_vec()));
    fonts
}

const FACE: TextFace<'static> = TextFace {
    path: Some("Fonts\\Kern.ttf"),
    size: 10.0,
    outline: TextOutline::None,
    shadow_room: 0,
    rule: LineRule::Pixel { px_per_unit: 1.0 },
    window: crate::render::inline_markup::WindowShape::STANDARD,
};

fn limits() -> ShapeLimits {
    ShapeLimits::wrapped(Some(30.0))
}

fn shape(
    fonts: &mut WowFontSystem,
    text: (&str, Option<char>),
    face: TextFace<'_>,
    limits: ShapeLimits,
) -> Rc<Buffer> {
    fonts.shape_text(text, &face, limits).unwrap()
}

#[test]
fn a_repeated_text_has_the_same_shape() {
    let mut fonts = fonts();
    let first = shape(&mut fonts, ("AVA VA", None), FACE, limits());
    let again = shape(&mut fonts, ("AVA VA", None), FACE, limits());
    assert!(Rc::ptr_eq(&first, &again));
    assert_eq!(first.layout_runs().count(), 2);
}

#[test]
fn another_argument_shapes_again() {
    let smooth = |drawn| LineRule::Smooth {
        px_per_unit: 1.0,
        face_ratio: 1.0,
        drawn,
    };
    let scaled = |face_ratio| LineRule::Scaled {
        px_per_unit: 1.0,
        face_ratio,
    };
    let rule = |rule| TextFace { rule, ..FACE };
    let text = ("AVA VA", None);
    let cases = [
        (text, FACE, limits()),
        (("AVA V", None), FACE, limits()),
        (("AVA VA", Some('A')), FACE, limits()),
        (text, FACE.with_path(None), limits()),
        (text, TextFace { size: 11.0, ..FACE }, limits()),
        (
            text,
            TextFace {
                outline: TextOutline::Outline,
                ..FACE
            },
            limits(),
        ),
        (text, rule(LineRule::Pixel { px_per_unit: 2.0 }), limits()),
        (text, rule(scaled(1.0)), limits()),
        (text, rule(scaled(2.0)), limits()),
        (text, rule(smooth(false)), limits()),
        (text, rule(smooth(true)), limits()),
        (
            text,
            FACE,
            ShapeLimits {
                wrap: Wrap::None,
                ..limits()
            },
        ),
        (
            text,
            FACE,
            ShapeLimits {
                width: Some(31.0),
                ..limits()
            },
        ),
        (
            text,
            FACE,
            ShapeLimits {
                width: None,
                ..limits()
            },
        ),
        (
            text,
            FACE,
            ShapeLimits {
                height: Some(10.0),
                ..limits()
            },
        ),
        (
            text,
            FACE,
            ShapeLimits {
                height: Some(20.0),
                ..limits()
            },
        ),
    ];
    let mut fonts = fonts();
    let shapes = cases.map(|(text, face, limits)| shape(&mut fonts, text, face, limits));
    for (index, one) in shapes.iter().enumerate() {
        for (other_index, other) in shapes.iter().enumerate().skip(index + 1) {
            assert!(!Rc::ptr_eq(one, other), "cases {index} and {other_index}");
        }
    }
}

#[test]
fn a_new_font_shapes_again() {
    let mut fonts = fonts();
    let before = shape(&mut fonts, ("AVA", None), FACE, limits());
    assert!(fonts.register_font("Fonts\\Other.ttf", KERN.to_vec()));
    let after = shape(&mut fonts, ("AVA", None), FACE, limits());
    assert!(!Rc::ptr_eq(&before, &after));
}

/// What drawing and measuring read of a shape.
fn drawn(shape: &Buffer) -> Vec<(usize, String, Vec<[f32; 3]>)> {
    let glyphs = |run: &cosmic_text::LayoutRun<'_>| {
        let steps = run.glyphs.iter();
        steps.map(|glyph| [glyph.x, glyph.w, run.line_y]).collect()
    };
    let runs = shape.layout_runs();
    runs.map(|run| (run.line_i, run.text.to_owned(), glyphs(&run)))
        .collect()
}

#[test]
fn another_limit_breaks_the_known_letters_as_new_ones() {
    let text = ("AVA VA\nVAVA AV A\n\nAV", Some('A'));
    let limited = |wrap, width, height| ShapeLimits {
        wrap,
        width,
        height,
    };
    // The low height cuts lines, which then have no shaped letters.
    let all = [
        limited(Wrap::WordOrGlyph, None, None),
        limited(Wrap::WordOrGlyph, Some(30.0), Some(5.0)),
        limited(Wrap::WordOrGlyph, Some(30.0), None),
        limited(Wrap::Glyph, Some(12.0), None),
        limited(Wrap::None, Some(12.0), None),
        limited(Wrap::WordOrGlyph, None, Some(100.0)),
    ];
    let mut known = fonts();
    let mut line_counts = Vec::new();
    for limits in all {
        let reused = drawn(&shape(&mut known, text, FACE, limits));
        let new = drawn(&shape(&mut fonts(), text, FACE, limits));
        assert_eq!(reused, new);
        line_counts.push(new.len());
    }
    assert!(line_counts[2] > line_counts[0], "{line_counts:?}");
}

#[test]
fn the_letters_of_a_text_are_known_for_every_limit() {
    let mut fonts = fonts();
    shape(&mut fonts, ("AVA VA", None), FACE, limits());
    let lines = |text: &str, face| {
        let key = LettersKey::new((text, None), &face);
        fonts.known_shapes.unbroken_lines(&key)
    };
    let known = lines("AVA VA", FACE).expect("the letters are kept");
    assert!(known.iter().all(|line| line.shape_opt().is_some()));
    assert!(known.iter().all(|line| line.layout_opt().is_none()));
    assert!(lines("AVA V", FACE).is_none());
    assert!(lines("AVA VA", TextFace { size: 11.0, ..FACE }).is_none());
}

#[test]
fn a_full_store_forgets_the_oldest_shape() {
    let mut known = KnownShapes::default();
    let key = |text: &str| LettersKey::new((text, None), &FACE);
    let one = shape(&mut fonts(), ("A", None), FACE, limits());
    let wide = ShapeLimits::wrapped(None);
    known.insert(key("0"), limits(), one.clone());
    known.insert(key("0"), wide, one.clone());
    for number in 2..MAX_SHAPES {
        known.insert(key(&number.to_string()), limits(), one.clone());
    }
    assert!(known.get(&key("0"), limits()).is_some());
    known.insert(key("A"), limits(), one.clone());
    assert!(known.get(&key("0"), limits()).is_none());
    assert!(known.get(&key("0"), wide).is_some(), "the next one stays");
    known.insert(key("B"), limits(), one.clone());
    assert!(known.get(&key("0"), wide).is_none());
    assert!(known.get(&key("2"), limits()).is_some());

    known.insert(key(&"V".repeat(MAX_BYTES - 1)), limits(), one.clone());
    assert!(known.get(&key("A"), limits()).is_none(), "too many bytes");
    assert!(known.get(&key("B"), limits()).is_some(), "one byte is free");
    known.insert(key(&"V".repeat(MAX_BYTES + 1)), limits(), one);
    assert_eq!(known.order.len(), 2, "a longer text is not kept");
}
