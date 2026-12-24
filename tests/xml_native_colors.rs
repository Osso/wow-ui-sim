//! `<Color color="NAME">` reads the client's GlobalColor rows while the XML loads,
//! never the Lua environment. Contract: docs/specs/xml-colors.md.
//! Wrath has no such table and keeps the Lua globals.
#![cfg(not(feature = "client-wrath"))]

use crate::common::blizzard_addon_harness::with_blizzard_addon_closure;
use crate::common::wowless_loader_fixture::{load_addon, write_addon};
use wow_ui_sim::lua_api::WowLuaEnv;

const ADDON_LUA: &str = r#"
local green = { r = 0, g = 1, b = 0, a = 1, GetRGBA = function() return 0, 1, 0, 1 end }
NORMAL_FONT_COLOR = green
XML_COLOR_ADDON_ONLY = green
"#;

const ADDON_XML: &str = r#"<Ui>
    <Font name="XmlColorKnownFont" virtual="false" font="Fonts\FRIZQT__.TTF">
        <FontHeight val="12"/>
        <Color color="NORMAL_FONT_COLOR"/>
        <Shadow>
            <Color color="NORMAL_FONT_COLOR" a="0.5"/>
            <Offset x="1" y="-1"/>
        </Shadow>
    </Font>
    <Font name="XmlColorUnknownFont" virtual="false" font="Fonts\FRIZQT__.TTF">
        <FontHeight val="12"/>
        <Color color="XML_COLOR_ADDON_ONLY"/>
    </Font>
    <FontString name="XmlColorStringTemplate" virtual="true" inherits="XmlColorKnownFont">
        <Color color="NORMAL_FONT_COLOR"/>
    </FontString>
    <StatusBar name="XmlColorBar">
        <BarTexture file="Interface\Buttons\WHITE8X8">
            <Color color="NORMAL_FONT_COLOR"/>
        </BarTexture>
    </StatusBar>
    <Frame name="XmlColorFrame">
        <Layers>
            <Layer level="ARTWORK">
                <FontString parentKey="Text" inherits="XmlColorKnownFont">
                    <Color color="NO_SUCH_COLOR" r="1" g="1" b="1"/>
                </FontString>
                <Texture parentKey="Half" file="Interface\Buttons\WHITE8X8">
                    <Color color="NO_SUCH_COLOR" a="0.2"/>
                </Texture>
                <Texture parentKey="Known" file="Interface\Buttons\WHITE8X8">
                    <Color color="NORMAL_FONT_COLOR" r="0" g="0" b="1"/>
                </Texture>
            </Layer>
        </Layers>
    </Frame>
</Ui>
"#;

fn load_fixture() -> (tempfile::TempDir, WowLuaEnv) {
    let root = tempfile::tempdir().unwrap();
    write_addon(
        root.path(),
        "XmlColors",
        "",
        &[("colors.lua", ADDON_LUA), ("colors.xml", ADDON_XML)],
    );
    let env = load_addon(root.path(), "XmlColors");
    (root, env)
}

fn rgba(env: &WowLuaEnv, call: &str) -> [f64; 4] {
    let (r, g, b, a): (f64, f64, f64, f64) = env.eval(&format!("return {call}")).unwrap();
    [r, g, b, a]
}

/// `NORMAL_FONT_COLOR` is gold on every client; the green byte differs by one.
fn assert_gold(actual: [f64; 4], alpha: f64, what: &str) {
    let [r, g, b, a] = actual;
    assert!(
        (r - 1.0).abs() < 0.001 && (g - 0.82).abs() < 0.005 && b.abs() < 0.001,
        "{what}: {actual:?}"
    );
    assert!((a - alpha).abs() < 0.001, "{what} alpha: {actual:?}");
}

fn assert_rgba(actual: [f64; 4], expected: [f64; 4], what: &str) {
    let close = actual
        .iter()
        .zip(expected)
        .all(|(a, e)| (a - e).abs() < 0.001);
    assert!(close, "{what}: expected {expected:?}, got {actual:?}");
}

#[test]
fn known_name_reads_the_client_row_and_not_the_lua_global() {
    let (_root, env) = load_fixture();

    assert_gold(rgba(&env, "XmlColorKnownFont:GetTextColor()"), 1.0, "font");
    assert_gold(
        rgba(&env, "XmlColorKnownFont:GetShadowColor()"),
        0.5,
        "shadow with a",
    );
    assert_gold(
        rgba(&env, "XmlColorFrame.Known:GetVertexColor()"),
        1.0,
        "texture: numeric r, g, b do not count",
    );
    assert_gold(
        rgba(
            &env,
            "UIParent:CreateFontString(nil, 'ARTWORK', 'XmlColorStringTemplate'):GetTextColor()",
        ),
        1.0,
        "font string template",
    );
}

#[test]
fn bar_texture_with_a_file_keeps_it_and_takes_the_vertex_color() {
    let (_root, env) = load_fixture();

    assert_gold(
        rgba(&env, "XmlColorBar:GetStatusBarTexture():GetVertexColor()"),
        1.0,
        "bar texture",
    );
}

#[test]
fn unknown_name_is_opaque_black() {
    let (_root, env) = load_fixture();

    assert_rgba(
        rgba(&env, "XmlColorUnknownFont:GetTextColor()"),
        [0.0, 0.0, 0.0, 1.0],
        "a name that only the addon defines",
    );
    assert_rgba(
        rgba(&env, "XmlColorFrame.Text:GetTextColor()"),
        [0.0, 0.0, 0.0, 1.0],
        "font string: numeric r, g, b do not count",
    );
    assert_rgba(
        rgba(&env, "XmlColorFrame.Half:GetVertexColor()"),
        [0.0, 0.0, 0.0, 0.2],
        "explicit a",
    );
}

#[test]
fn vendor_font_has_its_colours_without_color_lua() {
    with_blizzard_addon_closure(&["Blizzard_Fonts_Shared"], &[], |env, loaded| {
        assert!(
            !loaded.iter().any(|name| name == "Blizzard_SharedXMLBase"),
            "Color.lua ran: {loaded:?}"
        );
        assert_gold(rgba(env, "GlueFontNormal:GetTextColor()"), 1.0, "text");
        assert_rgba(
            rgba(env, "GlueFontNormal:GetShadowColor()"),
            [0.0, 0.0, 0.0, 1.0],
            "shadow BLACK_FONT_COLOR",
        );
    });
}
