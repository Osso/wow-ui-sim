use super::*;
use crate::font::{LineRule, WowFontSystem};
use crate::widget::TextOutline;
use cosmic_text::Wrap;

const KERN: &[u8] = include_bytes!("../../tests/fixtures/overhang_font/kern.ttf");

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

#[test]
fn a_full_store_forgets_the_old_shapes() {
    let mut fonts = fonts();
    let mut known = KnownShapes::default();
    let key = |text: &str| ShapeKey::new((text, None), &FACE, limits());
    let one = shape(&mut fonts, ("A", None), FACE, limits());
    for number in 0..MAX_TEXTS {
        known.insert(key(&number.to_string()), one.clone());
    }
    assert!(known.get(&key("0")).is_some());
    known.insert(key("A"), one.clone());
    assert!(known.get(&key("0")).is_none());
    known.insert(key(&"V".repeat(MAX_BYTES)), one.clone());
    assert!(
        known.get(&key("A")).is_none(),
        "too many bytes with the long text"
    );
    known.insert(key(&"V".repeat(MAX_BYTES + 1)), one);
    assert_eq!(known.shapes.len(), 1, "a longer text is not kept");
}
