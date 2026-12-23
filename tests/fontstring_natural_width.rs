//! Natural FontString width with glyph overhang (issue #89, item 53).
//!
//! `overhang.ttf` advances every glyph by half an em. At 20 px the ink of `f`
//! ends 18 px and that of `n` 9 px from its origin; `j` starts 6 px left of it.

use std::cell::RefCell;
use std::rc::Rc;
use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::render::font::WowFontSystem;

const FONT: &[u8] = include_bytes!("fixtures/overhang_font/overhang.ttf");

fn widths(text: &str) -> (f64, f64) {
    let mut fonts = WowFontSystem::new_without_casc();
    assert!(fonts.register_font("Fonts\\Overhang.ttf", FONT.to_vec()));
    let env = WowLuaEnv::new().unwrap();
    env.set_font_system(Rc::new(RefCell::new(fonts)));
    env.eval(&format!(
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
        ("nf", 28.0),
        ("fn", 20.0),
        ("n", 10.0),
        ("j", 10.0),
    ] {
        let (string_width, width) = widths(text);
        // The rasterizer may pad the bitmap edge by one pixel.
        let padding = if text.ends_with('f') { 1.0 } else { 0.0 };
        assert!(
            (expected..=expected + padding).contains(&string_width),
            "{text}: {string_width}, expected {expected}"
        );
        assert_eq!(width, string_width, "{text}");
    }
}
