//! `SetSpacing` / `GetSpacing` round-trip.
//!
//! The value is stored on `Frame.text_line_spacing` (for FontString /
//! EditBox widgets) or the font-object `__spacing` slot (for
//! GameFontNormal-style Font tables). These tests cover API round trips
//! and rendered text measurement without loading Blizzard UI.

use std::cell::RefCell;
use std::rc::Rc;
use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::render::font::{LineRule, TextFace, WowFontSystem};
use wow_ui_sim::widget::TextOutline;

fn env() -> WowLuaEnv {
    WowLuaEnv::new().expect("WowLuaEnv init")
}

#[test]
fn font_string_spacing_defaults_to_zero() {
    let env = env();
    let spacing: f64 = env
        .eval(
            r#"
            local frame = CreateFrame("Frame", nil, UIParent)
            local fs = frame:CreateFontString(nil, "ARTWORK", "GameFontNormal")
            return fs:GetSpacing()
            "#,
        )
        .unwrap();
    assert_eq!(spacing, 0.0);
}

#[test]
fn font_string_set_spacing_round_trips() {
    let env = env();
    let spacing: f64 = env
        .eval(
            r#"
            local frame = CreateFrame("Frame", nil, UIParent)
            local fs = frame:CreateFontString(nil, "ARTWORK", "GameFontNormal")
            fs:SetSpacing(7.5)
            return fs:GetSpacing()
            "#,
        )
        .unwrap();
    assert!((spacing - 7.5).abs() < 1e-4, "got {spacing}");
}

#[test]
fn edit_box_set_spacing_round_trips() {
    let env = env();
    let spacing: f64 = env
        .eval(
            r#"
            local eb = CreateFrame("EditBox", nil, UIParent)
            eb:SetSpacing(3)
            return eb:GetSpacing()
            "#,
        )
        .unwrap();
    assert_eq!(spacing, 3.0);
}

#[test]
fn font_object_set_spacing_round_trips() {
    let env = env();
    let spacing: f64 = env
        .eval(
            r#"
            GameFontNormal:SetSpacing(4.25)
            return GameFontNormal:GetSpacing()
            "#,
        )
        .unwrap();
    assert!((spacing - 4.25).abs() < 1e-4, "got {spacing}");
}

#[test]
fn font_string_and_font_object_are_independent() {
    let env = env();
    let (fs_val, font_val): (f64, f64) = env
        .eval(
            r#"
            -- Use a fresh font so prior tests in this file don't leak state.
            local MyFont = CreateFont("SpacingIndependenceFont")
            MyFont:SetSpacing(11)
            local frame = CreateFrame("Frame", nil, UIParent)
            local fs = frame:CreateFontString(nil, "ARTWORK", "SpacingIndependenceFont")
            fs:SetSpacing(2)
            return fs:GetSpacing(), MyFont:GetSpacing()
            "#,
        )
        .unwrap();
    assert_eq!(fs_val, 2.0, "FontString value");
    assert_eq!(font_val, 11.0, "Font object value");
}

#[test]
fn font_string_creation_snapshots_explicit_font_object_spacing() {
    let env = env();
    env.set_font_system(Rc::new(RefCell::new(WowFontSystem::new_without_casc())));
    let (baseline, spaced, auto_height, spacing): (f64, f64, f64, f64) = env
        .eval(
            r#"
            local plain = CreateFont("PlainSpacingSnapshotFont")
            plain:SetFont("Fonts\\FRIZQT__.TTF", 16)
            local font = CreateFont("SpacedSnapshotFont")
            font:CopyFontObject(plain)
            font:SetSpacing(6)
            local parent = CreateFrame("Frame", nil, UIParent)
            local control = parent:CreateFontString(nil, "ARTWORK", "PlainSpacingSnapshotFont")
            local fs = parent:CreateFontString(nil, "ARTWORK", "SpacedSnapshotFont")
            control:SetText("H\nH")
            fs:SetText("H\nH")
            return control:GetStringHeight(), fs:GetStringHeight(), fs:GetHeight(), fs:GetSpacing()
            "#,
        )
        .unwrap();
    assert!(baseline > 0.0, "must shape real text");
    assert!(
        (spaced - baseline - 6.0).abs() < 0.01,
        "{baseline} -> {spaced}"
    );
    assert!((auto_height - spaced).abs() < 0.01);
    assert_eq!(spacing, 6.0);
}

#[test]
fn set_font_object_snapshots_spacing_then_local_spacing_is_independent() {
    let env = env();
    env.set_font_system(Rc::new(RefCell::new(WowFontSystem::new_without_casc())));
    let (before, after, auto_height, inherited, local, font_spacing): (
        f64,
        f64,
        f64,
        f64,
        f64,
        f64,
    ) = env
        .eval(
            r#"
            local font = CreateFont("ExplicitSpacingSnapshotFont")
            font:SetFont("Fonts\\FRIZQT__.TTF", 16)
            font:SetSpacing(5)
            local fs = CreateFrame("Frame", nil, UIParent):CreateFontString(nil, "ARTWORK")
            fs:SetFont("Fonts\\FRIZQT__.TTF", 16)
            fs:SetText("H\nH")
            local before = fs:GetStringHeight()
            fs:SetFontObject(font)
            local after = fs:GetStringHeight()
            local auto_height = fs:GetHeight()
            local inherited = fs:GetSpacing()
            fs:SetSpacing(2)
            return before, after, auto_height, inherited, fs:GetSpacing(), font:GetSpacing()
            "#,
        )
        .unwrap();
    assert!(before > 0.0, "must shape real text");
    assert!((after - before - 5.0).abs() < 0.01, "{before} -> {after}");
    assert!((auto_height - after).abs() < 0.01);
    assert_eq!(inherited, 5.0);
    assert_eq!(local, 2.0);
    assert_eq!(font_spacing, 5.0);
}

#[test]
fn fontstring_spacing_changes_multiline_height_but_not_single_line() {
    let env = env();
    env.set_font_system(Rc::new(RefCell::new(WowFontSystem::new_without_casc())));
    let (before, after, single_before, single_after, lines): (f64, f64, f64, f64, f64) = env
        .eval(
            r#"
            local fs = CreateFrame("Frame", nil, UIParent):CreateFontString(nil, "ARTWORK")
            fs:SetFont("Fonts\\FRIZQT__.TTF", 16)
            fs:SetText("H\nH")
            local before = fs:GetStringHeight()
            fs:SetSpacing(6)
            local after = fs:GetStringHeight()
            local lines = fs:GetNumLines()
            fs:SetText("H")
            local single_after = fs:GetStringHeight()
            fs:SetSpacing(0)
            return before, after, fs:GetStringHeight(), single_after, lines
            "#,
        )
        .unwrap();
    assert!(before > 0.0, "must shape real text");
    assert!((after - before - 6.0).abs() < 0.01, "{before} -> {after}");
    assert_eq!(single_before, single_after);
    assert_eq!(lines, 2.0);
}

#[test]
fn fontstring_spacing_keeps_line_count_without_font_system() {
    let env = env();
    let (before, after): (f64, f64) = env
        .eval(
            r#"
            local fs = CreateFrame("Frame", nil, UIParent):CreateFontString(nil, "ARTWORK")
            fs:SetFont("Fonts\\FRIZQT__.TTF", 16)
            fs:SetText("H\nH")
            local before = fs:GetNumLines()
            fs:SetSpacing(6)
            return before, fs:GetNumLines()
            "#,
        )
        .unwrap();
    assert_eq!(before, 2.0);
    assert_eq!(after, 2.0);
}

#[test]
fn fontstring_spacing_updates_auto_text_height() {
    let env = env();
    env.set_font_system(Rc::new(RefCell::new(WowFontSystem::new_without_casc())));
    let (before, after, measured): (f64, f64, f64) = env
        .eval(
            r#"
            local fs = CreateFrame("Frame", nil, UIParent):CreateFontString(nil, "ARTWORK")
            fs:SetFont("Fonts\\FRIZQT__.TTF", 16)
            fs:SetText("H\nH")
            local before = fs:GetHeight()
            fs:SetSpacing(6)
            return before, fs:GetHeight(), fs:GetStringHeight()
            "#,
        )
        .unwrap();
    assert!(before > 0.0);
    assert!((after - before - 6.0).abs() < 0.01, "{before} -> {after}");
    assert!((after - measured).abs() < 0.01);
}

#[test]
fn fontstring_spacing_changes_wrapped_height_with_text_scale() {
    let env = env();
    let fonts = Rc::new(RefCell::new(WowFontSystem::new_without_casc()));
    // Two lines at text scale 1.5: the width holds "H " at that scale.
    let face = TextFace {
        path: Some("Fonts\\FRIZQT__.TTF"),
        size: 16.0,
        outline: TextOutline::None,
        shadow_room: 0,
        rule: LineRule::Pixel { px_per_unit: 1.5 },
        window: wow_ui_sim::render::inline_markup::WindowShape::STANDARD,
    };
    let width = fonts.borrow_mut().measure_text_width("H ", &face) * 1.5 + 1.0;
    env.set_font_system(fonts);
    let (before, after, unwrapped, after_unwrapped): (f64, f64, f64, f64) = env
        .eval(&format!(
            r#"
            local fs = CreateFrame("Frame", nil, UIParent):CreateFontString(nil, "ARTWORK")
            fs:SetFont("Fonts\\FRIZQT__.TTF", 16)
            fs:SetText("H H")
            fs:SetWidth({width})
            fs:SetTextScale(1.5)
            local before = fs:GetStringHeight()
            fs:SetSpacing(6)
            local after = fs:GetStringHeight()
            fs:SetWidth(400)
            local after_unwrapped = fs:GetStringHeight()
            fs:SetSpacing(0)
            return before, after, fs:GetStringHeight(), after_unwrapped
            "#,
        ))
        .unwrap();
    assert!(before > 0.0);
    // The text scale does not apply to the spacing (answer 213).
    assert!((after - before - 6.0).abs() < 0.01, "{before} -> {after}");
    assert_eq!(unwrapped, after_unwrapped);
}

// Answer 277 (a): a FontString stores 0 for a negative spacing from the setter,
// from XML and from its Font object. The Font object keeps the negative value.
#[test]
fn a_font_string_stores_zero_for_a_negative_spacing() {
    let env = env();
    let dir = tempfile::tempdir().unwrap();
    let toc = dir.path().join("Spacing.toc");
    std::fs::write(&toc, "## Title: Spacing\nSpacing.xml\n").unwrap();
    std::fs::write(
        dir.path().join("Spacing.xml"),
        r#"
        <Ui xmlns="http://www.blizzard.com/wow/ui/">
          <FontString name="NegativeSpacingTemplate" virtual="true" spacing="-13"/>
          <Frame name="SpacingOwner"><Layers><Layer>
            <FontString parentKey="Own" inherits="GameFontNormal" spacing="-13"/>
          </Layer></Layers></Frame>
        </Ui>
        "#,
    )
    .unwrap();
    wow_ui_sim::loader::load_addon(&env.loader_env(), &toc).unwrap();
    env.exec(
        r#"
        local function check(fs, case)
            assert(fs:GetSpacing() == 0, case .. ": " .. fs:GetSpacing())
        end
        check(SpacingOwner.Own, "XML attribute")
        check(SpacingOwner:CreateFontString(nil, "ARTWORK", "NegativeSpacingTemplate"), "template")

        local fs = SpacingOwner:CreateFontString(nil, "ARTWORK", "GameFontNormal")
        fs:SetSpacing(4)
        fs:SetSpacing(-13)
        check(fs, "setter")

        local font = CreateFont("NegativeSpacingFont")
        font:SetFont("Fonts\\FRIZQT__.TTF", 12, "")
        font:SetSpacing(-13)
        local linked = SpacingOwner:CreateFontString(nil, "ARTWORK")
        linked:SetFontObject(font)
        check(linked, "Font object")
        font:SetSpacing(-14)
        check(linked, "Font object change")
        assert(font:GetSpacing() == -14, "Font " .. font:GetSpacing())
        "#,
    )
    .unwrap();
}

// Answer 277 (b): two lines of 12 do not fit in 20, as with spacing 0.
#[test]
fn a_negative_spacing_gives_no_more_lines() {
    let env = env();
    env.set_font_system(Rc::new(RefCell::new(WowFontSystem::new_without_casc())));
    env.set_display_size(1024.0, 768.0).unwrap();
    env.exec(
        r#"
        for _, spacing in ipairs({ -12, -13 }) do
            local fs = UIParent:CreateFontString(nil, "ARTWORK")
            fs:SetFont("Fonts\\FRIZQT__.TTF", 12, "")
            fs:SetPoint("CENTER")
            fs:SetSpacing(spacing)
            fs:SetHeight(20)
            fs:SetText("a\nb")
            assert(fs:IsTruncated())
            assert(math.abs(fs:GetStringHeight() - 24) < 0.001, fs:GetStringHeight())
            fs:SetWidth(200)
            assert(math.abs(fs:GetStringHeight() - 12) < 0.001, fs:GetStringHeight())
        end
        "#,
    )
    .unwrap();
}
