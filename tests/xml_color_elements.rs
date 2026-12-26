//! `<BarColor>`, `<Shadow>`, the font family `<Color>` and `<HighlightColor>`
//! reach the object that the XML declares. Contract: docs/specs/xml-colors.md.
//! Wrath has no `<Shadow>` or font family `<Color>` use.
#![cfg(not(feature = "client-wrath"))]

use crate::common::blizzard_addon_harness::with_blizzard_addon_closure;
use crate::common::wowless_loader_fixture::{load_addon, write_addon};
use wow_ui_sim::lua_api::WowLuaEnv;

fn rgba(env: &WowLuaEnv, call: &str) -> [f64; 4] {
    let (r, g, b, a): (f64, f64, f64, f64) = env.eval(&format!("return {call}")).unwrap();
    [r, g, b, a]
}

fn assert_rgba(actual: [f64; 4], expected: [f64; 4], what: &str) {
    let close = actual
        .iter()
        .zip(expected)
        .all(|(a, e)| (a - e).abs() < 0.001);
    assert!(close, "{what}: expected {expected:?}, got {actual:?}");
}

/// Blizzard_FrameXML/Timer.xml (a template) and OverrideActionBar.xml (a frame
/// that the XML load creates).
#[test]
fn vendor_status_bars_take_their_bar_color() {
    with_blizzard_addon_closure(&["Blizzard_OverrideActionBar"], &[], |env, _| {
        env.exec("TimerBar = CreateFrame('Frame', 'XmlTimerBar', UIParent, 'StartTimerBar')")
            .unwrap();

        assert_rgba(
            rgba(env, "XmlTimerBarStatusBar:GetStatusBarColor()"),
            [1.0, 0.0, 0.0, 1.0],
            "template bar",
        );
        assert_rgba(
            rgba(env, "OverrideActionBar.xpBar:GetStatusBarColor()"),
            [0.58, 0.0, 0.55, 1.0],
            "loaded bar",
        );
    });
}

/// `<Shadow><Color color="NEW_FEATURE_SHADOW_COLOR"/></Shadow>` replaces the
/// black shadow of GameFontHighlight.
#[test]
fn vendor_font_string_takes_its_shadow_color() {
    with_blizzard_addon_closure(&["Blizzard_SharedXML"], &[], |env, _| {
        env.exec("NewLabel = CreateFrame('Frame', nil, UIParent, 'NewFeatureLabelTemplate')")
            .unwrap();

        let expected = rgba(env, "NEW_FEATURE_SHADOW_COLOR:GetRGBA()");
        assert_ne!(expected, [0.0, 0.0, 0.0, 1.0]);
        assert_rgba(
            rgba(env, "NewLabel.Label:GetShadowColor()"),
            expected,
            "label shadow",
        );
    });
}

const SHADOW_TEMPLATE_XML: &str = r#"<Ui>
    <FontString name="XmlShadowStringTemplate" virtual="true" font="Fonts\FRIZQT__.TTF">
        <FontHeight val="12"/>
        <Shadow>
            <Color r="1" g="0.5"/>
            <Offset><AbsDimension x="2" y="-3"/></Offset>
        </Shadow>
    </FontString>
</Ui>
"#;

/// No vendor FontString template has a `<Shadow>`, so an addon declares one.
#[test]
fn font_string_template_gives_its_shadow_to_create_font_string() {
    let root = tempfile::tempdir().unwrap();
    write_addon(
        root.path(),
        "XmlShadows",
        "",
        &[("shadows.xml", SHADOW_TEMPLATE_XML)],
    );
    let env = load_addon(root.path(), "XmlShadows");
    env.exec("Shadowed = UIParent:CreateFontString(nil, 'ARTWORK', 'XmlShadowStringTemplate')")
        .unwrap();

    assert_rgba(
        rgba(&env, "Shadowed:GetShadowColor()"),
        [1.0, 0.5, 0.0, 1.0],
        "an absent channel is 0",
    );
    let offset: (f64, f64) = env.eval("return Shadowed:GetShadowOffset()").unwrap();
    assert_eq!(offset, (2.0, -3.0));
}

/// Fonts.xml writes these offsets as `<Shadow x="1" y="-1">`: a font family, the font
/// that inherits it, and a font with its own shadow.
#[test]
fn vendor_fonts_take_the_offset_written_on_the_shadow() {
    with_blizzard_addon_closure(&["Blizzard_Fonts_Shared"], &[], |env, _| {
        for font in [
            "SystemFont_Shadow_Small",
            "GameFontNormalSmall",
            "QuestFont_Shadow_Huge",
        ] {
            let offset: (f64, f64) = env
                .eval(&format!("return {font}:GetShadowOffset()"))
                .unwrap();
            assert_eq!(offset, (1.0, -1.0), "{font}");
        }
    });
}

/// Blizzard_Fonts_Shared/Shared/GameFonts.xml: the roman member of
/// QuestFont_Super_Huge is gold, and a font that inherits the family copies it.
#[test]
fn vendor_font_family_takes_the_member_color() {
    with_blizzard_addon_closure(&["Blizzard_Fonts_Shared"], &[], |env, _| {
        let gold = [1.0, 0.82, 0.0, 1.0];
        assert_rgba(
            rgba(env, "QuestFont_Super_Huge:GetTextColor()"),
            gold,
            "family",
        );
        assert_rgba(
            rgba(
                env,
                "UIParent:CreateFontString(nil, 'ARTWORK', 'QuestFont_Super_Huge'):GetTextColor()",
            ),
            gold,
            "font string",
        );
    });
}

/// The only vendor use: SendMailBodyEditBox. Classic clients do not have it.
#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
#[test]
fn vendor_edit_box_takes_its_highlight_color() {
    with_blizzard_addon_closure(&["Blizzard_MailFrame"], &[], |env, _| {
        assert_rgba(
            rgba(env, "SendMailBodyEditBox:GetHighlightColor()"),
            [0.82, 0.82, 0.82, 1.0],
            "highlight",
        );
    });
}
