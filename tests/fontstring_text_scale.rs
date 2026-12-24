//! A scaled FontString wraps as it draws (docs/specs/fontstring-text-scale.md).

use std::cell::RefCell;
use std::rc::Rc;
use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::render::font::WowFontSystem;

#[test]
fn text_scale_wraps_in_the_unscaled_width() {
    let env = WowLuaEnv::new().expect("WowLuaEnv init");
    env.set_font_system(Rc::new(RefCell::new(WowFontSystem::new_without_casc())));
    let (lines, scaled_lines, height, scaled_height): (f64, f64, f64, f64) = env
        .eval(
            r#"
            local fs = UIParent:CreateFontString(nil, "ARTWORK")
            fs:SetFont("Fonts\\FRIZQT__.TTF", 16)
            fs:SetText("MMMM MMMM")
            fs:SetWidth(fs:GetStringWidth() + 10)
            local lines, height = fs:GetNumLines(), fs:GetStringHeight()
            fs:SetTextScale(2)
            return lines, fs:GetNumLines(), height, fs:GetStringHeight()
            "#,
        )
        .unwrap();
    assert_eq!(lines, 1.0);
    assert!(scaled_lines >= 2.0, "{scaled_lines}");
    assert!(
        scaled_height >= 4.0 * height - 0.01,
        "{height} {scaled_height}"
    );
}

/// The stored size of an auto-size FontString follows each font setter.
#[test]
fn font_setters_measure_an_auto_size_font_string_again() {
    let env = WowLuaEnv::new().expect("WowLuaEnv init");
    env.set_font_system(Rc::new(RefCell::new(WowFontSystem::new_without_casc())));
    env.exec(
        r#"
        local fs = UIParent:CreateFontString(nil, "ARTWORK")
        fs:SetFont("Fonts\\FRIZQT__.TTF", 12)
        fs:SetPoint("CENTER")
        fs:SetText("MMMM MMMM")
        local width, height = fs:GetWidth(), fs:GetHeight()
        local function follows(setter)
            local w, h = fs:GetWidth(), fs:GetHeight()
            assert(w > width and h > height, setter .. " kept the old size")
            assert(math.abs(w - fs:GetStringWidth()) < 0.5, setter .. " width")
            assert(math.abs(h - fs:GetStringHeight()) < 0.5, setter .. " height")
            width, height = w, h
        end
        fs:SetFont("Fonts\\FRIZQT__.TTF", 16)
        follows("SetFont")
        fs:SetFontHeight(20)
        follows("SetFontHeight")
        fs:SetTextScale(2)
        follows("SetTextScale")
        "#,
    )
    .unwrap();
}
