//! UNKNOWN native EditBox XML-loader behavior probes from contributor observations.
//! L2 does not prove FontString child selection, font/color application, identity or precedence.
#![cfg(feature = "optional-tests")]

use wow_ui_sim::loader::load_addon;
use wow_ui_sim::lua_api::WowLuaEnv;

const TEMPLATES: &str = r#"<Ui xmlns="http://www.blizzard.com/wow/ui/">
    <Font name="EditBoxTextProbeFont" virtual="true" font="Fonts\ARIALN.TTF" height="14">
        <Color r="1.0" g="1.0" b="1.0"/>
    </Font>
    <EditBox name="EditBoxTextVisualTemplate" virtual="true">
        <FontString inherits="EditBoxTextProbeFont"/>
        <TextInsets left="16" right="20" bottom="0" top="0"/>
    </EditBox>
    <EditBox name="EditBoxTextSearchTemplate" inherits="EditBoxTextVisualTemplate" virtual="true"/>
    <EditBox name="EditBoxTextRightTemplate" virtual="true">
        <FontString inherits="EditBoxTextProbeFont" justifyH="RIGHT">
            <Color r="0.5" g="0.25" b="0.0"/>
        </FontString>
    </EditBox>
    <EditBox name="EditBoxTextXmlBox" parent="UIParent" inherits="EditBoxTextSearchTemplate" autoFocus="false"/>
</Ui>"#;

fn env_with_templates() -> (WowLuaEnv, tempfile::TempDir) {
    let env = WowLuaEnv::new().unwrap();
    let addon = tempfile::tempdir().unwrap();
    std::fs::write(
        addon.path().join("EditBoxTextProbe.toc"),
        "## Title: EditBoxTextProbe\ntemplates.xml\n",
    )
    .unwrap();
    std::fs::write(addon.path().join("templates.xml"), TEMPLATES).unwrap();
    load_addon(
        &env.loader_env(),
        &addon.path().join("EditBoxTextProbe.toc"),
    )
    .unwrap();
    (env, addon)
}

// UNKNOWN: L2 does not prove the native default horizontal justification.
#[test]
fn a_new_editbox_justifies_its_text_left() {
    let (env, _addon) = env_with_templates();
    let justify: String = env
        .eval(r#"return CreateFrame("EditBox", nil, UIParent):GetJustifyH()"#)
        .unwrap();
    assert_eq!(justify, "LEFT");
}

// Item 42 establishes owned Font identity. XML source selection and visuals remain preservation checks.
#[test]
fn an_editbox_takes_the_font_of_its_inherited_font_string_element() {
    let (env, _addon) = env_with_templates();
    use wow_ui_sim::client_profile::{ACTIVE, ClientProfile};
    let owned = matches!(
        ACTIVE,
        ClientProfile::Retail | ClientProfile::Ptr | ClientProfile::WowForever
    );
    let probe: (bool, bool, f64, f64, f64, String) = env
        .eval(&format!(
            r#"
            local runtime = CreateFrame("EditBox", nil, UIParent, "EditBoxTextSearchTemplate")
            local r, g, b = runtime:GetTextColor()
            local function matchesSource(box)
                local font = box:GetFontObject()
                if {owned} then return font:GetFontObject() == EditBoxTextProbeFont end
                return font == EditBoxTextProbeFont
            end
            return matchesSource(runtime), matchesSource(EditBoxTextXmlBox),
                r, g, b,
                runtime:GetJustifyH()
            "#
        ))
        .unwrap();
    assert_eq!(probe, (true, true, 1.0, 1.0, 1.0, "LEFT".to_string()));
}

// UNKNOWN: L2 does not prove native XML justification or color application order.
#[test]
fn an_editbox_font_string_element_sets_justification_and_color() {
    let (env, _addon) = env_with_templates();
    let probe: (String, f64, f64, f64) = env
        .eval(
            r#"
            local box = CreateFrame("EditBox", nil, UIParent, "EditBoxTextRightTemplate")
            local r, g, b = box:GetTextColor()
            return box:GetJustifyH(), r, g, b
            "#,
        )
        .unwrap();
    assert_eq!(probe, ("RIGHT".to_string(), 0.5, 0.25, 0.0));
}

// UNKNOWN: L2 verifies the constructor's zero inset values, not inherited XML inset selection.
#[test]
fn an_editbox_takes_the_text_insets_of_its_template() {
    let (env, _addon) = env_with_templates();
    let probe: (f64, f64, f64, f64) = env
        .eval(
            r#"
            local runtime = CreateFrame("EditBox", nil, UIParent, "EditBoxTextSearchTemplate")
            local left, right = runtime:GetTextInsets()
            local xmlLeft, xmlRight = EditBoxTextXmlBox:GetTextInsets()
            return left, right, xmlLeft, xmlRight
            "#,
        )
        .unwrap();
    assert_eq!(probe, (16.0, 20.0, 16.0, 20.0));
}
