//! Inline `|T`/`|A` icons take their width in measured text, as the client's
//! `GetStringWidth` reports it, and GameTooltip lines with icons widen the
//! tooltip by the icons' widths.
use std::cell::RefCell;
use std::rc::Rc;
use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::render::WowFontSystem;

fn widths(text_a: &str, text_b: &str) -> (f64, f64) {
    let env = WowLuaEnv::new().unwrap();
    env.eval(&format!(
        r#"
        local fs = UIParent:CreateFontString(nil, "ARTWORK")
        fs:SetFont("Fonts\\FRIZQT__.TTF", 12, "")
        fs:SetText({text_a:?})
        local a = fs:GetStringWidth()
        fs:SetText({text_b:?})
        return a, fs:GetStringWidth()
        "#
    ))
    .unwrap()
}

/// VERIFIED (answer 291 E): measuring adds the icon width without rounding, and
/// the text before and after the icon as if it stood alone.
fn assert_icon_width(text: &str, (before, after): (&str, &str), icon: f64) {
    let (before, after) = widths(before, after);
    let (total, _) = widths(text, "");
    assert!(
        (total - before - icon - after).abs() < 0.01,
        "{text}: {total}, expected {before} + {icon} + {after}"
    );
}

// VERIFIED R88e.6: accepted width contributes. The exact 20-unit size is INFERRED.
#[test]
fn atlas_icon_adds_its_width() {
    assert_icon_width("3 |A:hud-backpack:14:20|a2", ("3 ", "2"), 20.0);
}

// VERIFIED (answer 291 E): only drawing rounds the pen after an icon.
#[test]
fn a_measured_icon_keeps_its_fractional_width() {
    let env = WowLuaEnv::new().unwrap();
    let (prefix, suffix, total): (f64, f64, f64) = env
        .eval(
            r#"
            local fs = UIParent:CreateFontString(nil, "ARTWORK")
            fs:SetFont("Fonts\\FRIZQT__.TTF", 13.7, "")
            fs:SetTextScale(1.3)
            fs:SetText("W")
            local prefix = fs:GetStringWidth()
            fs:SetText("i")
            local suffix = fs:GetStringWidth()
            fs:SetText("W|A:hud-backpack:10:10.5|ai")
            return prefix, suffix, fs:GetStringWidth()
            "#,
        )
        .unwrap();
    let expected = prefix + 10.5 * 1.3 + suffix;
    assert!(
        (total - expected).abs() < 0.01,
        "prefix {prefix}, suffix {suffix}, total {total}, expected {expected}"
    );
}

// VERIFIED R88d: zero height uses the caller metric; mapping it to line height is INFERRED.
#[test]
fn texture_zero_height_uses_inferred_line_metric() {
    let env = WowLuaEnv::new().unwrap();
    let line: f64 = env
        .eval(
            r#"
            local fs = UIParent:CreateFontString(nil, "ARTWORK")
            fs:SetFont("Fonts\\FRIZQT__.TTF", 12, "")
            fs:SetText("ab")
            return fs:GetStringHeight()
            "#,
        )
        .unwrap();
    assert!(line > 0.0);
    let text = "a|TInterface\\Icons\\INV_Misc_QuestionMark:0|tb";
    assert_icon_width(text, ("a", "b"), line);
}

// VERIFIED R88d: a missing height rejects the token; its zero-width measurement is INFERRED.
#[test]
fn texture_icon_without_size_takes_no_room() {
    let (plain, with_icon) = widths("ab", "a|TInterface\\Icons\\INV_Misc_QuestionMark|tb");
    assert!(
        (with_icon - plain).abs() < 0.01,
        "plain {plain}, with icon {with_icon}"
    );
}

// INFERRED: zero atlas width uses the caller metric, mapped here to line height.
#[test]
fn atlas_zero_width_uses_inferred_line_metric() {
    let (_, line) = widths("ab", "|A:hud-backpack:0:0|a");
    assert!(line > 0.0);
    assert_icon_width("a|A:hud-backpack:24:0|ab", ("a", "b"), line);
}

// VERIFIED R88e.6: a taller accepted icon raises line height; exact size 32 is INFERRED.
#[test]
fn a_tall_icon_raises_the_line() {
    let env = WowLuaEnv::new().unwrap();
    let (text, tall): (f64, f64) = env
        .eval(
            r#"
            local fs = UIParent:CreateFontString(nil, "ARTWORK")
            fs:SetFont("Fonts\\FRIZQT__.TTF", 12, "")
            fs:SetText("X")
            local a = fs:GetStringHeight()
            fs:SetText("X|TInterface\\Icons\\INV_Misc_QuestionMark:32|t")
            return a, fs:GetStringHeight()
            "#,
        )
        .unwrap();
    assert!(
        text < 32.0 && (tall - 32.0).abs() < 0.01,
        "text {text}, tall {tall}"
    );
}

// VERIFIED R88e.6: accepted width contributes. The exact 110-unit size is INFERRED.
#[test]
fn texture_icon_width_overrides_its_height() {
    let text = "x|TInterface\\Buttons\\WHITE8X8:1:110:0:0:8:8:0:8:0:8:110:110:110|t";
    assert_icon_width(text, ("x", ""), 110.0);
}

// INFERRED: the simulator's text-scale mapping retains the contributor's Forever measurements.
#[test]
fn text_scale_scales_the_icons_with_the_glyphs() {
    let env = WowLuaEnv::new().unwrap();
    let (before, after, with_icon): (f64, f64, f64) = env
        .eval(
            r#"
            local fs = UIParent:CreateFontString(nil, "ARTWORK")
            fs:SetFont("Fonts\\FRIZQT__.TTF", 12, "")
            fs:SetTextScale(2)
            fs:SetText("a")
            local before = fs:GetStringWidth()
            fs:SetText("b")
            local after = fs:GetStringWidth()
            fs:SetText("a|A:hud-backpack:10:10|ab")
            return before, after, fs:GetStringWidth()
            "#,
        )
        .unwrap();
    assert!(
        (with_icon - before - after - 20.0).abs() < 0.01,
        "before {before}, after {after}, with icon {with_icon}"
    );
}

// R88d verifies cached width and height division by FontString scale. The steps
// are whole screen pixels: `VA` in `kern.ttf` is 7 + 8 px wide at 10 px and
// 13 + 14 px at 20 px, so 13.5 local units at scale 2.
#[test]
fn string_metrics_are_local_to_fontstring_scale() {
    let mut fonts = WowFontSystem::new_without_casc();
    let data = include_bytes!("fixtures/overhang_font/kern.ttf");
    assert!(fonts.register_font("Fonts\\Kern.ttf", data.to_vec()));
    let env = WowLuaEnv::new().unwrap();
    env.set_font_system(Rc::new(RefCell::new(fonts)));
    let metrics: (f64, f64, f64, f64) = env
        .eval(
            r#"
            local fs = UIParent:CreateFontString(nil, "ARTWORK")
            fs:SetFont("Fonts\\Kern.ttf", 10, "")
            fs:SetText("VA")
            local width, height = fs:GetStringWidth(), fs:GetStringHeight()
            fs:SetScale(2)
            return width, height, fs:GetStringWidth(), fs:GetStringHeight()
            "#,
        )
        .unwrap();
    assert_eq!(metrics, (15.0, 10.0, 13.5, 10.0));
}

// R88e.6 verifies that each shown left FontString region height enters the row total.
#[test]
fn tooltip_height_adds_each_left_fontstring_row() {
    let env = WowLuaEnv::new().unwrap();
    let (one_row, two_rows, three_rows, first_height, second_height, third_height): (
        f64,
        f64,
        f64,
        f64,
        f64,
        f64,
    ) = env
        .eval(
            r#"
            GameTooltip:ClearLines()
            GameTooltip:SetOwner(UIParent, "ANCHOR_NONE")
            GameTooltip:AddLine("Repeated row")
            GameTooltip:Show()
            local one = GameTooltip:GetHeight()
            local first_height = GameTooltip:GetLeftLine(1):GetHeight()
            GameTooltip:AddLine("Repeated row")
            GameTooltip:Show()
            local two = GameTooltip:GetHeight()
            local second_height = GameTooltip:GetLeftLine(2):GetHeight()
            GameTooltip:AddLine("Repeated row")
            GameTooltip:Show()
            local three = GameTooltip:GetHeight()
            local third_height = GameTooltip:GetLeftLine(3):GetHeight()
            return one, two, three, first_height, second_height, third_height
            "#,
        )
        .unwrap();
    let second_row_spacing = two_rows - one_row - second_height;
    let third_row_spacing = three_rows - two_rows - third_height;
    assert!(
        first_height > 0.0,
        "first left region height {first_height}"
    );
    assert!(
        second_height > 0.0,
        "second left region height {second_height}"
    );
    assert!(
        third_height > 0.0,
        "third left region height {third_height}"
    );
    assert!(
        (second_row_spacing - third_row_spacing).abs() < 0.01,
        "second row spacing {second_row_spacing}, third row spacing {third_row_spacing}"
    );
}

// INFERRED: icon-only line height and the default native vertical mode remain unknown.
#[test]
fn icon_only_text_is_one_line_high() {
    let env = WowLuaEnv::new().unwrap();
    let (text, icon_only): (f64, f64) = env
        .eval(
            r#"
            local fs = UIParent:CreateFontString(nil, "ARTWORK")
            fs:SetFont("Fonts\\FRIZQT__.TTF", 12, "")
            fs:SetText("X")
            local a = fs:GetStringHeight()
            fs:SetText("|TInterface\\Buttons\\WHITE8X8:1:110|t")
            return a, fs:GetStringHeight()
            "#,
        )
        .unwrap();
    assert!(
        icon_only > 0.0 && (icon_only - text).abs() < 0.01,
        "text {text}, icon only {icon_only}"
    );
}

// Measured text breaks where drawn text breaks: an icon takes its width there.
#[test]
fn a_wide_icon_wraps_measured_text_like_drawn_text() {
    let env = WowLuaEnv::new().unwrap();
    env.set_font_system(Rc::new(RefCell::new(WowFontSystem::new_without_casc())));
    let (line, lines, height): (f64, f64, f64) = env
        .eval(
            r#"
            local fs = UIParent:CreateFontString(nil, "ARTWORK")
            fs:SetFont("Fonts\\FRIZQT__.TTF", 12, "")
            fs:SetWidth(100)
            fs:SetText("ab")
            local line = fs:GetStringHeight()
            fs:SetText("ab |TInterface\\Buttons\\WHITE8X8:12:90|t")
            return line, fs:GetNumLines(), fs:GetStringHeight()
            "#,
        )
        .unwrap();
    assert_eq!(lines, 2.0, "the icon does not fit after the text");
    assert!(
        height >= 2.0 * line - 0.01,
        "line {line}, two lines {height}"
    );
}
