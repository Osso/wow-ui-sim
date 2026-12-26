//! `SetSecurityDisableSetText` (spec: docs/specs/editbox-security-disable-set-text.md).
#![cfg(not(feature = "client-wrath"))]

use super::env;
use crate::common::type_into_editbox;
use wow_ui_sim::loader::load_addon;
use wow_ui_sim::lua_api::WowLuaEnv;

/// Each Lua writer, equal text included, raises the client error and keeps the text.
const EXPECT_BLOCKED: &str = r#"
    function ExpectBlocked(box, label, taintLine)
        local before = box:GetText()
        local writes = {
            {'SetText', 'replacement'}, {'SetText', before}, {'SetNumber', 7}, {'Insert', 'x'},
        }
        for _, write in ipairs(writes) do
            local method = write[1]
            local ok, err = pcall(box[method], box, write[2])
            local message = label..':'..method..'(): Call is illegal when disabled by security settings.'
            assert(not ok, method..' was not blocked')
            assert(err:find(message..taintLine, 1, true), err)
            assert(taintLine ~= '' or not err:find('Lua Taint', 1, true), err)
            assert(box:GetText() == before, method..' changed the text')
        end
    end
"#;

#[test]
fn flagged_editbox_rejects_secure_lua_writes_without_events() {
    let env = env();
    env.exec(EXPECT_BLOCKED).unwrap();
    env.exec(
        r#"
        CreateFrame('EditBox', 'SecuredTextBox', UIParent):SetText('kept')
    "#,
    )
    .unwrap();
    env.fire_on_update(0.016).unwrap();
    env.exec(
        r#"
        SecurityEvents = {}
        local box = SecuredTextBox
        for _, script in ipairs({'OnTextSet', 'OnTextChanged', 'OnChar'}) do
            box:SetScript(script, function() SecurityEvents[#SecurityEvents + 1] = script end)
        end
        local watcher = CreateFrame('Frame')
        watcher:RegisterEvent('ADDON_ACTION_BLOCKED')
        watcher:RegisterEvent('ADDON_ACTION_FORBIDDEN')
        watcher:SetScript('OnEvent', function(_, event)
            SecurityEvents[#SecurityEvents + 1] = event
        end)
        box:SetSecurityDisableSetText()
        ExpectBlocked(box, 'SecuredTextBox', '')
        local anonymous = CreateFrame('EditBox')
        anonymous:SetSecurityDisableSetText()
        ExpectBlocked(anonymous, 'EditBox', '')
    "#,
    )
    .unwrap();
    env.fire_on_update(0.016).unwrap();
    env.exec("assert(#SecurityEvents == 0, table.concat(SecurityEvents, ','))")
        .unwrap();
}

#[test]
fn flagged_editbox_rejects_tainted_lua_writes_with_the_taint_line() {
    let env = env();
    env.exec(EXPECT_BLOCKED).unwrap();
    env.exec(
        r#"
        local box = CreateFrame('EditBox', 'TaintedSecuredBox', UIParent)
        box:SetText('kept')
        local function addon()
            box:SetSecurityDisableSetText()
            ExpectBlocked(box, 'TaintedSecuredBox', '\nLua Taint: SecurityProbe')
        end
        debug.setobjecttaint(addon, 'SecurityProbe')
        addon()
    "#,
    )
    .unwrap();
}

#[test]
fn flagged_editbox_keeps_typed_text_through_input_mode_setters() {
    let env = env();
    env.exec("CreateFrame('EditBox', 'TypedSecuredBox', UIParent):SetSecurityDisableSetText()")
        .unwrap();
    type_into_editbox(&env, "TypedSecuredBox", "12");
    env.exec(
        r#"
        local box = TypedSecuredBox
        assert(box:GetText() == '12', box:GetText())
        box:SetNumeric(true)
        box:SetNumericFullRange(true)
        box:SetAlphabeticOnly(true)
        box:SetPassword(true)
        assert(box:GetText() == '12', box:GetText())
    "#,
    )
    .unwrap();
}

#[test]
fn enter_types_no_newline_in_a_flagged_multiline_editbox() {
    let env = env();
    env.exec(
        r#"
        CreateFrame('EditBox', 'OpenLines', UIParent):SetMultiLine(true)
        CreateFrame('EditBox', 'SecuredLines', UIParent):SetMultiLine(true)
        SecuredLines:SetSecurityDisableSetText()
    "#,
    )
    .unwrap();
    for name in ["OpenLines", "SecuredLines"] {
        type_into_editbox(&env, name, "ab");
        env.send_key_press("ENTER", None).unwrap();
    }
    env.exec("assert(OpenLines:GetText() == 'ab\\n'); assert(SecuredLines:GetText() == 'ab')")
        .unwrap();
}

const XML: &str = r#"<Ui>
    <EditBox name="XmlSecuredTemplate" virtual="true" securityDisableSetText="true"/>
    <EditBox name="XmlSecuredTrue" parent="UIParent"
        securityDisableSetText="true" securityDisablePaste="true"/>
    <EditBox name="XmlSecuredFalse" parent="UIParent"
        securityDisableSetText="false" securityDisablePaste="false"/>
    <EditBox name="XmlSecuredInherited" parent="UIParent"
        inherits="XmlSecuredTemplate" securityDisableSetText="false"/>
    <EditBox name="XmlSecuredSearch" parent="UIParent"
        securityDisableSetText="true" secureReferenceKey="LFGListSearchBox"/>
</Ui>"#;

fn load_xml(env: &WowLuaEnv) {
    let directory = tempfile::tempdir().expect("temporary addon directory");
    let toc = directory.path().join("SecurityDisableXml.toc");
    std::fs::write(directory.path().join("SecurityDisableXml.xml"), XML).expect("write XML");
    std::fs::write(&toc, "SecurityDisableXml.xml\n").expect("write TOC");
    load_addon(&env.loader_env(), &toc).expect("load XML");
}

/// `(securityDisableSetText, securityDisablePaste)` of the named box.
fn security_flags(env: &WowLuaEnv, name: &str) -> (bool, bool) {
    let state = env.state().borrow();
    let id = state.widgets.get_id_by_name(name).expect(name);
    let frame = state.widgets.get(id).expect(name);
    (
        frame.editbox_security_disable_set_text,
        frame.editbox_security_disable_paste,
    )
}

#[test]
fn xml_security_disable_attributes_set_flags_only_when_true() {
    let env = env();
    load_xml(&env);
    env.exec("CreateFrame('EditBox', 'XmlSecuredRuntime', UIParent, 'XmlSecuredTemplate')")
        .unwrap();
    for (name, expected) in [
        ("XmlSecuredTrue", (true, true)),
        ("XmlSecuredFalse", (false, false)),
        ("XmlSecuredInherited", (true, false)),
        ("XmlSecuredRuntime", (true, false)),
    ] {
        assert_eq!(security_flags(&env, name), expected, "{name}");
    }
    env.exec(
        r#"
        assert(not pcall(XmlSecuredTrue.SetText, XmlSecuredTrue, 'a'))
        XmlSecuredFalse:SetText('a')
        assert(XmlSecuredFalse:GetText() == 'a')
    "#,
    )
    .unwrap();
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
#[test]
fn native_search_clear_empties_a_flagged_search_box() {
    let env = env();
    load_xml(&env);
    type_into_editbox(&env, "XmlSecuredSearch", "dungeon");
    env.exec(
        r#"
        assert(XmlSecuredSearch:GetText() == 'dungeon')
        C_LFGList.ClearSearchTextFields()
        assert(XmlSecuredSearch:GetText() == '')
    "#,
    )
    .unwrap();
}
