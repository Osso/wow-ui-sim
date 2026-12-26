//! Anchored wrapped text is measured again after a change of the UI scale or the
//! screen size (docs/specs/fontstring-spacing.md).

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
