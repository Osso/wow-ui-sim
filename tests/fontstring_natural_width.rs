//! Natural FontString width with glyph overhang (issue #89, item 53).
//!
//! `overhang.ttf` advances every glyph by half an em: 10 px at 20 px, a step of
//! 11 px. The last letter takes its bitmap and its left bearing: 16 + 2 px for
//! `f`, 8 + 1 px for `n` and 15 - 6 px for `j` (answers 214 and 291).

use std::cell::RefCell;
use std::rc::Rc;
use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::render::font::WowFontSystem;

const OVERHANG: &[u8] = include_bytes!("fixtures/overhang_font/overhang.ttf");
const KERN: &[u8] = include_bytes!("fixtures/overhang_font/kern.ttf");

fn env() -> WowLuaEnv {
    let mut fonts = WowFontSystem::new_without_casc();
    assert!(fonts.register_font("Fonts\\Overhang.ttf", OVERHANG.to_vec()));
    assert!(fonts.register_font("Fonts\\Kern.ttf", KERN.to_vec()));
    let env = WowLuaEnv::new().unwrap();
    env.set_font_system(Rc::new(RefCell::new(fonts)));
    env
}

fn widths(text: &str) -> (f64, f64) {
    env()
        .eval(&format!(
            r#"
        local text = UIParent:CreateFontString()
        text:SetFont("Fonts\\Overhang.ttf", 20, "")
        text:SetPoint("CENTER")
        text:SetText("{text}")
        return text:GetStringWidth(), text:GetWidth()
        "#
        ))
        .unwrap()
}

#[test]
fn only_the_last_glyph_adds_its_overhang() {
    for (text, expected) in [
        ("f", 18.0),
        ("nf", 29.0),
        ("fn", 20.0),
        ("n", 9.0),
        ("j", 9.0),
    ] {
        let (string_width, width) = widths(text);
        assert_eq!(string_width, expected, "{text}");
        assert_eq!(width, string_width, "{text}");
    }
}

/// The widths of `VA` in `kern.ttf` of `size`, before and after `change`.
fn widths_around(size: f64, change: &str) -> (f64, f64) {
    env()
        .eval(&format!(
            r#"
            local text = UIParent:CreateFontString()
            text:SetFont("Fonts\\Kern.ttf", {size}, "")
            text:SetText("VA")
            local before = text:GetStringWidth()
            {change}
            return before, text:GetStringWidth()
            "#
        ))
        .unwrap()
}

// At 10 px `V` steps 7 px before `A`, which ends after 8 px.
#[test]
fn set_text_height_scales_the_width_of_the_old_face() {
    let (before, after) = widths_around(10.0, "text:SetTextHeight(13)");
    assert_eq!(before, 15.0);
    assert!((after - 15.0 * 1.3).abs() < 0.001, "{after}");
}

// The face of 10.4 units has 10 px: a scaled text would be 15.6 wide.
#[test]
fn set_text_height_with_the_same_height_does_nothing() {
    assert_eq!(
        widths_around(10.4, "text:SetTextHeight(10.4)"),
        (15.0, 15.0)
    );
}

// At 13 px `V` steps 10 - 1 px and `A` ends after 11 px.
#[test]
fn set_font_loads_a_new_face_after_set_text_height() {
    let change = r#"text:SetTextHeight(13) text:SetFont("Fonts\\Kern.ttf", 13, "")"#;
    let (_, after) = widths_around(10.0, change);
    assert!((after - 20.0).abs() < 0.001, "{after}");
}

// The second Font has the size that the text already has, and nothing else differs.
#[test]
fn set_font_object_loads_a_new_face_after_set_text_height() {
    let width: f64 = env()
        .eval(
            r#"
            local function font(name, size)
                local object = CreateFont(name)
                object:SetFont("Fonts\\Kern.ttf", size, "")
                return object
            end
            local text = UIParent:CreateFontString()
            text:SetFontObject(font("KernTen", 10))
            text:SetText("VA")
            text:SetTextHeight(13)
            text:SetFontObject(font("KernThirteen", 13))
            return text:GetStringWidth()
            "#,
        )
        .unwrap();
    assert!((width - 20.0).abs() < 0.001, "{width}");
}

#[test]
fn the_widest_explicit_line_gives_the_width() {
    // A later line also has the step from the letter before it, 11 px (answer 304).
    for (text, width) in [("n\\nnf", 40.0), ("nnnf\\nn", 51.0), ("n\\nnf\\n", 40.0)] {
        assert_eq!(widths(text), (width, width), "{text}");
    }
}

// A positive x takes whole pixels before the line; y and the color take none
// (answer 444).
#[test]
fn a_shadow_adds_its_x_to_the_width() {
    for (change, width) in [
        ("text:SetShadowOffset(1, -1)", 16.0),
        ("text:SetShadowOffset(0.5, -5)", 16.0),
        ("text:SetShadowOffset(-2, 0)", 15.0),
        (
            "text:SetShadowColor(0, 0, 0, 0) text:SetShadowOffset(1, -1)",
            16.0,
        ),
        (
            "text:SetShadowOffset(1, -1) text:SetShadowOffset(0, 0)",
            15.0,
        ),
    ] {
        assert_eq!(widths_around(10.0, change), (15.0, width), "{change}");
    }
}

// The face has 10 px: 15 px of text and 1 px of shadow, in units of half a pixel.
#[test]
fn the_shadow_counts_in_pixels_of_the_face() {
    let widths: (f64, f64) = env()
        .eval(
            r#"
            local frame = CreateFrame("Frame", nil, UIParent)
            frame:SetScale(0.5)
            local text = frame:CreateFontString()
            text:SetFont("Fonts\\Kern.ttf", 20, "")
            text:SetText("VA")
            local before = text:GetStringWidth()
            text:SetShadowOffset(1, -1)
            return before, text:GetStringWidth()
            "#,
        )
        .unwrap();
    assert_eq!(widths, (30.0, 32.0));
}

#[test]
fn the_shadow_of_a_font_object_is_in_the_width() {
    let width: f64 = env()
        .eval(
            r#"
            local object = CreateFont("KernShadow")
            object:SetFont("Fonts\\Kern.ttf", 10, "")
            object:SetShadowOffset(1, -1)
            local text = UIParent:CreateFontString()
            text:SetFontObject(object)
            text:SetText("VA")
            return text:GetStringWidth()
            "#,
        )
        .unwrap();
    assert_eq!(width, 16.0);
}

/// Answer 288: the width stays until the text is measured again.
#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
#[test]
fn a_read_width_stays_after_a_new_shadow_of_the_font_object() {
    let widths: (f64, f64, f64) = env()
        .eval(
            r#"
            local object = CreateFont("LaterShadow")
            object:SetFont("Fonts\\Kern.ttf", 10, "")
            local text = UIParent:CreateFontString()
            text:SetFontObject(object)
            text:SetText("VA")
            local before = text:GetStringWidth()
            object:SetShadowOffset(1, -1)
            local kept = text:GetStringWidth()
            text:SetText("V")
            text:SetText("VA")
            return before, kept, text:GetStringWidth()
            "#,
        )
        .unwrap();
    assert_eq!(widths, (15.0, 15.0, 16.0));
}

// `A A` takes 20 px and `VA` 15 px: the shadow leaves too little room for both.
#[test]
fn a_shadow_takes_room_from_wrapped_and_shortened_text() {
    let (lines, whole, cut): (f64, bool, bool) = env()
        .eval(
            r#"
            local function text_of(value, width)
                local text = UIParent:CreateFontString()
                text:SetFont("Fonts\\Kern.ttf", 10, "")
                text:SetPoint("CENTER")
                text:SetWidth(width)
                text:SetText(value)
                return text
            end
            local wrapped = text_of("A A", 20)
            local height = wrapped:GetHeight()
            wrapped:SetShadowOffset(1, -1)
            local short = text_of("VA", 15)
            short:SetWordWrap(false)
            local before = short:IsTruncated()
            short:SetShadowOffset(1, -1)
            return wrapped:GetHeight() / height, not before, short:IsTruncated()
            "#,
        )
        .unwrap();
    assert_eq!((lines, whole, cut), (2.0, true, true));
}

// 35 px hold `A A`, then `AV A`: 8 + 8 + 4 + 8 px. Wrath has no `GetWrappedWidth`.
#[cfg(not(feature = "client-wrath"))]
#[test]
fn the_wrapped_width_is_the_widest_line_with_its_shadow() {
    let widths: (f64, f64) = env()
        .eval(
            r#"
            local text = UIParent:CreateFontString()
            text:SetFont("Fonts\\Kern.ttf", 10, "")
            text:SetWidth(35)
            text:SetText("A A AV A")
            local before = text:GetWrappedWidth()
            text:SetShadowOffset(1, -1)
            return before, text:GetWrappedWidth()
            "#,
        )
        .unwrap();
    assert_eq!(widths, (28.0, 29.0));
}

// The scenario tracker compares the two widths to find a stage name on two lines.
#[cfg(not(feature = "client-wrath"))]
#[test]
fn the_wrapped_width_of_one_line_is_its_string_width() {
    for scale in [0.64, 0.9, 1.0, 1.1] {
        let widths: (f64, f64) = env()
            .eval(&format!(
                r#"
                local frame = CreateFrame("Frame", nil, UIParent)
                frame:SetScale({scale})
                local text = frame:CreateFontString()
                text:SetFont("Fonts\\Kern.ttf", 13, "")
                text:SetWidth(500)
                text:SetText("A VA AV A VAVA A")
                return text:GetStringWidth(), text:GetWrappedWidth()
                "#
            ))
            .unwrap();
        assert!(widths.0 > 0.0);
        assert_eq!(widths.0, widths.1, "scale {scale}");
    }
}

// The heads of the PvP match table take their wrapped width as their width.
#[cfg(not(feature = "client-wrath"))]
#[test]
fn text_as_wide_as_its_wrapped_width_keeps_its_lines() {
    for (scale, shadow) in [(1.0, 0), (1.0, 1), (0.64, 0), (0.64, 1), (0.9, 1)] {
        let (before, after): ((f64, f64), (f64, f64)) = env()
            .eval::<(f64, f64, f64, f64)>(&format!(
                r#"
                local frame = CreateFrame("Frame", nil, UIParent)
                frame:SetScale({scale})
                local text = frame:CreateFontString()
                text:SetFont("Fonts\\Kern.ttf", 13, "")
                text:SetShadowOffset({shadow}, -{shadow})
                text:SetText("A VA AV A VAVA A VAV AA V")
                text:SetWidth(85)
                local lines, width = text:GetNumLines(), text:GetWrappedWidth()
                text:SetWidth(width)
                return lines, width, text:GetNumLines(), text:GetWrappedWidth()
                "#
            ))
            .map(|(lines, width, new_lines, new_width)| ((lines, width), (new_lines, new_width)))
            .unwrap();
        assert!(before.0 > 1.0, "{before:?}");
        assert_eq!(before, after, "scale {scale}, shadow {shadow}");
    }
}

// 10 `A` in the width of `AA...`: only `SetWidth` with a height or a line limit gives the
// width of the cut copy, a size from anchors does not (answer 471).
#[test]
fn text_cut_by_its_own_size_has_the_width_of_the_cut_copy() {
    let env = env();
    for (setup, is_cut) in [
        ("fs:SetWordWrap(false) fs:SetWidth(cut)", false),
        (
            "fs:SetWordWrap(false) fs:SetWidth(cut) fs:SetHeight(10)",
            true,
        ),
        (
            "fs:SetWordWrap(false) fs:SetWidth(cut) fs:SetMaxLines(1)",
            true,
        ),
        ("fs:SetWidth(cut) fs:SetMaxLines(1)", true),
        ("fs:SetWidth(cut) fs:SetHeight(10)", true),
        ("fs:SetWidth(cut)", false),
        ("fs:SetWidth(full) fs:SetMaxLines(1)", false),
        (
            "fs:SetMaxLines(1) fs:SetPoint('RIGHT', UIParent, 'LEFT', cut, 0)",
            false,
        ),
    ] {
        let (cut, full, width): (f64, f64, f64) = env
            .eval(&format!(
                r#"
                local function text_of(value)
                    local fs = UIParent:CreateFontString()
                    fs:SetFont("Fonts\\Kern.ttf", 10, "")
                    fs:SetPoint("LEFT")
                    fs:SetText(value)
                    return fs
                end
                local cut = text_of("AA..."):GetStringWidth()
                local fs = text_of("AAAAAAAAAA")
                local full = fs:GetStringWidth()
                {setup}
                return cut, full, fs:GetStringWidth()
                "#
            ))
            .unwrap();
        assert_eq!(full, 80.0);
        assert!(cut < full, "{cut}");
        assert_eq!(width, if is_cut { cut } else { full }, "{setup}");
    }
}

// Without word wrap the second line is not drawn, but its "..." is in the copy
// (answers 420, B 1, and 471).
#[test]
fn the_cut_copy_has_the_lines_that_are_not_drawn() {
    let (copy, full, width): (f64, f64, f64) = env()
        .eval(
            r#"
            local function text_of(value)
                local fs = UIParent:CreateFontString()
                fs:SetFont("Fonts\\Kern.ttf", 10, "")
                fs:SetPoint("LEFT")
                fs:SetText(value)
                return fs
            end
            local fs = text_of("A\nAAAAAAAAAA")
            local full = fs:GetStringWidth()
            fs:SetWordWrap(false)
            fs:SetWidth(text_of("AA..."):GetStringWidth())
            fs:SetMaxLines(2)
            return text_of("A\nAA..."):GetStringWidth(), full, fs:GetStringWidth()
            "#,
        )
        .unwrap();
    assert!(copy < full, "{copy}, {full}");
    assert_eq!(width, copy);
}

/// `GetNumLines` and `GetWrappedWidth` of `text` in `kern.ttf` of 10 px after `setup`.
#[cfg(not(feature = "client-wrath"))]
fn lines_and_width(env: &WowLuaEnv, text: &str, setup: &str) -> (f64, f64) {
    env.eval(&format!(
        r#"
        local fs = UIParent:CreateFontString()
        fs:SetFont("Fonts\\Kern.ttf", 10, "")
        fs:SetPoint("LEFT")
        {setup}
        fs:SetText("{text}")
        return fs:GetNumLines(), fs:GetWrappedWidth()
        "#
    ))
    .unwrap()
}

// `A` takes 8 px and a space 4 (answer 471): without word wrap a line ends at the letter
// that does not fit, and the spaces there stay on it.
#[cfg(not(feature = "client-wrath"))]
#[test]
fn text_without_word_wrap_is_measured_in_pieces_of_letters() {
    let env = env();
    for (text, width, expected) in [
        ("AA AAA", 30, (2.0, 28.0)),
        ("AAA AA", 25, (2.0, 28.0)),
        ("AAAAA", 17, (3.0, 16.0)),
        ("AAA\\nAAAA", 24, (3.0, 24.0)),
        ("AAA", 24, (1.0, 24.0)),
        // Narrower than the first letter: the whole line.
        ("AAAAA", 7, (1.0, 40.0)),
        // An icon of 5 * 10 / 11.2 = 4.464 px counts like a letter (answer 417).
        ("AA|T133784:5|tAAA", 30, (2.0, 28.464)),
        ("AA|T133784:5|tA", 20, (2.0, 16.0)),
        ("|T133784:5|tAA A", 24, (2.0, 24.464)),
    ] {
        let setup = format!("fs:SetWordWrap(false) fs:SetWidth({width})");
        let (lines, wrapped) = lines_and_width(&env, text, &setup);
        assert_eq!(lines, expected.0, "{text}");
        assert!((wrapped - expected.1).abs() < 0.001, "{text}: {wrapped}");
    }
    // Words: `AA `, then `AAA`.
    let words = lines_and_width(&env, "AA AAA", "fs:SetWidth(30)");
    assert_eq!(words, (2.0, 24.0));
}

#[cfg(not(feature = "client-wrath"))]
#[test]
fn the_wrapped_width_uses_a_width_from_anchors() {
    let env = env();
    let anchored = r#"fs:SetPoint("RIGHT", UIParent, "LEFT", 30, 0)"#;
    assert_eq!(lines_and_width(&env, "AA AAA", anchored), (2.0, 24.0));
    let letters = format!("{anchored} fs:SetWordWrap(false)");
    assert_eq!(lines_and_width(&env, "AA AAA", &letters), (2.0, 28.0));
}
