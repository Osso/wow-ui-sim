//! `<Shadow>` of fonts and font strings: docs/specs/xml-colors.md, "Shadows".
use super::*;

/// The XML body of each `<Shadow>` and the offset that `GetShadowOffset` returns.
const OFFSETS: [(&str, &str, &str); 11] = [
    (
        "on Shadow",
        r#"<Shadow x="1" y="-1"/>"#,
        "1.000000,-1.000000",
    ),
    (
        "in AbsDimension",
        r#"<Shadow><Offset><AbsDimension x="1" y="-1"/></Offset></Shadow>"#,
        "1.000000,-1.000000",
    ),
    (
        "on Offset",
        r#"<Shadow><Offset x="1" y="-1"/></Shadow>"#,
        "0.000781,-0.000781",
    ),
    (
        "in RelDimension",
        r#"<Shadow><Offset><RelDimension x="1" y="-1"/></Offset></Shadow>"#,
        "1.000000,-1.000000",
    ),
    (
        "Offset wins over Shadow",
        r#"<Shadow x="5" y="5"><Offset x="1" y="-1"/></Shadow>"#,
        "0.000781,-0.000781",
    ),
    (
        "an empty Offset wins too",
        r#"<Shadow x="5" y="5"><Offset/></Shadow>"#,
        "0.000000,0.000000",
    ),
    (
        "a dimension wins over Offset",
        r#"<Shadow><Offset x="5" y="5"><AbsDimension x="1" y="-1"/></Offset></Shadow>"#,
        "1.000000,-1.000000",
    ),
    (
        "the first dimension wins",
        r#"<Shadow><Offset><RelDimension x="3" y="-3"/><AbsDimension x="1" y="-1"/></Offset></Shadow>"#,
        "3.000000,-3.000000",
    ),
    (
        "a missing number",
        r#"<Shadow x="2"/>"#,
        "2.000000,0.000000",
    ),
    (
        "a missing number of a dimension",
        r#"<Shadow><Offset x="5" y="5"><AbsDimension x="2"/></Offset></Shadow>"#,
        "2.000000,0.000000",
    ),
    ("no offset", "<Shadow/>", "0.000000,0.000000"),
];

/// Each object inherits a red shadow at (7, -7), which its own `<Shadow>` replaces.
fn shadow_fixture() -> String {
    let mut fonts = String::new();
    let mut strings = String::new();
    for (index, (_, shadow, _)) in OFFSETS.iter().enumerate() {
        fonts.push_str(&format!(
            r#"<Font name="XmlShadowFont{index}" inherits="XmlShadowBase" virtual="true">{shadow}</Font>
            <FontString name="XmlShadowTemplate{index}" inherits="XmlShadowBase" virtual="true">{shadow}</FontString>"#
        ));
        strings.push_str(&format!(
            r#"<FontString name="XmlShadowString{index}" inherits="XmlShadowBase">{shadow}</FontString>
            <FontString name="XmlShadowOfFont{index}" inherits="XmlShadowFont{index}"/>"#
        ));
    }
    format!(
        r#"<Ui>
        <Font name="XmlShadowBase" font="Fonts\FRIZQT__.TTF" height="12" virtual="true">
            <Shadow x="7" y="-7"><Color r="1" g="0" b="0"/></Shadow>
        </Font>
        {fonts}
        <Frame name="XmlShadowOwner" parent="UIParent"><Layers><Layer level="ARTWORK">
            {strings}
            <FontString name="XmlShadowInherited" inherits="XmlShadowBase"/>
        </Layer></Layers></Frame>
        </Ui>"#
    )
}

/// Clean-room answer 290: VERIFIED on Mists and Retail, INFERRED on the other clients.
#[test]
fn every_form_of_a_shadow_offset_is_stored_as_the_client_stores_it() {
    let ctx = load_test_xml("xml-shadow-offset", &shadow_fixture());
    for (index, (what, _, expected)) in OFFSETS.iter().enumerate() {
        for object in [
            format!("XmlShadowFont{index}"),
            format!("XmlShadowString{index}"),
            format!("XmlShadowOfFont{index}"),
            format!("XmlShadowOwner:CreateFontString(nil, 'ARTWORK', 'XmlShadowTemplate{index}')"),
        ] {
            let offset: String = ctx
                .env
                .eval(&format!(
                    "return string.format('%.6f,%.6f', ({object}):GetShadowOffset())"
                ))
                .unwrap();
            assert_eq!(&offset, expected, "{what}: {object}");
        }
    }
}

#[test]
fn a_shadow_without_a_color_is_opaque_black() {
    let ctx = load_test_xml("xml-shadow-color", &shadow_fixture());
    for object in [
        "XmlShadowFont0",
        "XmlShadowString0",
        "XmlShadowOfFont0",
        "XmlShadowOwner:CreateFontString(nil, 'ARTWORK', 'XmlShadowTemplate0')",
    ] {
        ctx.assert_lua_str(
            &format!("return string.format('%d,%d,%d,%d', ({object}):GetShadowColor())"),
            "0,0,0,1",
        );
    }
}

#[test]
fn a_string_without_a_shadow_element_keeps_the_shadow_of_its_font() {
    let ctx = load_test_xml("xml-shadow-inherited", &shadow_fixture());
    ctx.assert_lua_str(
        r#"
        return (function()
            local x, y = XmlShadowInherited:GetShadowOffset()
            local r, g, b, a = XmlShadowInherited:GetShadowColor()
            return string.format("%d,%d|%d,%d,%d,%d", x, y, r, g, b, a)
        end)()
        "#,
        "7,-7|1,0,0,1",
    );
}
