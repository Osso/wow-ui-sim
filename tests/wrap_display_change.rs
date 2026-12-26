//! Wrapped text is measured again after a change of the scale or the screen size
//! (docs/specs/fontstring-spacing.md, docs/specs/fontstring-letter-steps.md).

use std::cell::RefCell;
use std::rc::Rc;
use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::render::font::WowFontSystem;

/// A FontString whose width is the width of UIParent less 800 units.
const SETUP: &str = r#"
    Wrapped = UIParent:CreateFontString(nil, "ARTWORK")
    Wrapped:SetFont("Fonts\\FRIZQT__.TTF", 16)
    Wrapped:SetPoint("TOPLEFT")
    Wrapped:SetPoint("TOPRIGHT", -800, 0)
    Wrapped:SetText(string.rep("word ", 40))
"#;

/// The stored auto height and a fresh measurement.
fn heights(env: &WowLuaEnv) -> (f64, f64) {
    env.eval("return Wrapped:GetHeight(), Wrapped:GetStringHeight()")
        .unwrap()
}

fn env_with_wrapped_text() -> WowLuaEnv {
    let env = WowLuaEnv::new().expect("WowLuaEnv init");
    env.set_font_system(Rc::new(RefCell::new(WowFontSystem::new_without_casc())));
    env.set_screen_size(1024.0, 768.0);
    env.exec(SETUP).unwrap();
    env
}

fn assert_shorter_auto_height(env: &WowLuaEnv, before: f64) {
    let (auto, measured) = heights(env);
    assert!(auto < before, "{auto} {before}");
    assert!((auto - measured).abs() < 0.01, "{auto} {measured}");
}

#[test]
fn a_ui_scale_change_measures_anchored_text_again() {
    let env = env_with_wrapped_text();
    let (before, _) = heights(&env);
    env.exec(r#"SetCVar("useUiScale", "1") SetCVar("uiScale", "0.75")"#)
        .unwrap();
    assert_shorter_auto_height(&env, before);
}

#[test]
fn a_screen_size_change_measures_anchored_text_again() {
    let env = env_with_wrapped_text();
    let (before, _) = heights(&env);
    env.set_screen_size(1600.0, 768.0);
    assert_shorter_auto_height(&env, before);
}

/// 31 letters of 20 units in a width of 355. `overhang.ttf` advances each by half
/// an em. At 20 px a step is 11 px and the last letter ends after 9: 339 units,
/// one line. At 10 px a step is 6 px and the end 6: 372 units, two lines.
const FIXED_WIDTH: &str = r#"
    Owner = CreateFrame("Frame", nil, UIParent)
    Owner:SetSize(400, 100)
    Owner:SetPoint("CENTER")
    Fixed = Owner:CreateFontString(nil, "ARTWORK")
    Fixed:SetFont("Fonts\\Overhang.ttf", 20, "")
    Fixed:SetPoint("TOP")
    Fixed:SetWidth(355)
    Fixed:SetText(string.rep("n", 15) .. " " .. string.rep("n", 15))
    Below = CreateFrame("Frame", nil, Owner)
    Below:SetSize(10, 10)
    Below:SetPoint("TOP", Fixed, "BOTTOM")
"#;

fn env_with_fixed_width() -> WowLuaEnv {
    let mut fonts = WowFontSystem::new_without_casc();
    let overhang = include_bytes!("fixtures/overhang_font/overhang.ttf");
    assert!(fonts.register_font("Fonts\\Overhang.ttf", overhang.to_vec()));
    let env = WowLuaEnv::new().expect("WowLuaEnv init");
    env.set_font_system(Rc::new(RefCell::new(fonts)));
    env.set_screen_size(1024.0, 768.0);
    env.exec(FIXED_WIDTH).unwrap();
    env
}

/// The height, a fresh measurement and the anchor on the bottom all have `height`.
fn assert_fixed_width_height(env: &WowLuaEnv, height: f64) {
    let read: Vec<f64> = env
        .eval(
            "return { Fixed:GetHeight(), Fixed:GetStringHeight(), Fixed:GetTop() - Below:GetTop() }",
        )
        .unwrap();
    assert!(
        read.iter().all(|value| (value - height).abs() < 0.01),
        "{read:?} {height}"
    );
}

#[test]
fn a_parent_scale_change_measures_fixed_width_text_again() {
    let env = env_with_fixed_width();
    assert_fixed_width_height(&env, 20.0);
    env.exec("Owner:SetScale(0.5)").unwrap();
    assert_fixed_width_height(&env, 40.0);
}

#[test]
fn a_window_height_change_measures_fixed_width_text_again() {
    let env = env_with_fixed_width();
    assert_fixed_width_height(&env, 20.0);
    // The same canvas at half a pixel per unit.
    env.set_display_size(512.0, 384.0).unwrap();
    assert_fixed_width_height(&env, 40.0);
}
