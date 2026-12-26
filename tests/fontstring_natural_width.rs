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
