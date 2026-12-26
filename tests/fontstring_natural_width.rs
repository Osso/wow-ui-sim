//! Natural FontString width with glyph overhang (issue #89, item 53).
//!
//! `overhang.ttf` advances every glyph by half an em: 10 px at 20 px, a step of
//! 11 px. The last letter takes its bitmap and its left bearing: 16 + 2 px for
//! `f`, 8 + 1 px for `n` and 15 - 6 px for `j` (answers 214 and 291).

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
