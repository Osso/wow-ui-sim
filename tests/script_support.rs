//! Scripts that an object does not take. Contract: docs/specs/script-support.md.
#![cfg(not(feature = "client-wrath"))]

use crate::common::wowless_loader_fixture::write_addon;
use wow_ui_sim::client_profile::{ACTIVE, ClientProfile};
use wow_ui_sim::lua_api::WowLuaEnv;

const PROBE: &str = r#"
    Named = CreateFrame("Frame", "ScriptOwner")
    Plain = CreateFrame("Frame")
    function Failure(object, method, script)
        local ok, message = pcall(object[method], object, script, function() end)
        assert(not ok, method .. " accepted " .. script)
        return message
    end
    function ExpectFailure(object, method, script, text)
        local message = Failure(object, method, script)
        assert(message:find(text, 1, true), message)
    end
"#;

const TYPES: &str = r#"
    local button, check = CreateFrame("Button"), CreateFrame("CheckButton")
    for _, script in ipairs({ "OnClick", "PreClick", "PostClick", "OnDoubleClick" }) do
        assert(button:HasScript(script) and check:HasScript(script), script)
        assert(Plain:HasScript(script) == false, script)
    end
    local group = Plain:CreateAnimationGroup()
    local fade = group:CreateAnimation("Alpha")
    assert(group:HasScript("OnLoop") and not fade:HasScript("OnLoop"))
    assert(fade:HasScript("OnFinished") and not fade:HasScript("OnEvent"))
    assert(not Plain:HasScript("OnFinished"))
    assert(not Plain:HasScript("OnEnterPressed"))
    local edit, model = CreateFrame("EditBox"), CreateFrame("PlayerModel")
    assert(edit:HasScript("OnEnterPressed") and edit:HasScript("OnTextChanged"))
    assert(model:HasScript("OnModelLoaded") and not edit:HasScript("OnModelLoaded"))
    assert(not Plain:HasScript("OnTextChanged") and not Plain:HasScript("OnModelLoaded"))
    assert(Plain:HasScript("OnNoSuchScript") == false)
"#;

const ANY_CASE: &str = r#"
    local function handler() end
    Plain:SetScript("ONSHOW", handler)
    assert(Plain:GetScript("OnShow") == handler and Plain:GetScript("onshow") == handler)
    Plain:SetScript("onshow", nil)
    assert(Plain:GetScript("OnShow") == nil)
"#;

const RETAIL_ERRORS: &str = r##"
    local function expectOwner(object, method, script, owner)
        ExpectFailure(object, method, script, owner .. ":" .. method
            .. "(): Cannot assign script handler for '" .. script:lower()
            .. "' (script type not supported by this object)")
    end
    local button = CreateFrame("Button", "ScriptButton")
    expectOwner(button, "SetScript", "OnValueChanged", "ScriptButton")
    expectOwner(button, "HookScript", "OnValueChanged", "ScriptButton")
    expectOwner(Plain:CreateFontString(), "SetScript", "OnClick", "FontString")
    expectOwner(Plain, "SetScript", "OnClick", "Frame")
    assert(select("#", Plain:GetScript("OnClick")) == 0)
    assert(select("#", Plain:GetScript("OnShow")) == 1)
    ExpectFailure(Plain, "SetScript", "OnNoSuchScript",
        "Usage: self:SetScript(scriptTypeName [, script])")
    ExpectFailure(Plain, "HookScript", "OnNoSuchScript",
        "Usage: local success = self:HookScript(scriptTypeName, script [, bindingType])")
    ExpectFailure(Plain, "GetScript", "OnNoSuchScript",
        "Usage: local script = self:GetScript(scriptTypeName [, bindingType])")
"##;

const CLASSIC_ERRORS: &str = r#"
    for _, method in ipairs({ "SetScript", "HookScript", "GetScript" }) do
        for _, script in ipairs({ "OnClick", "OnNoSuchScript" }) do
            local text = "%s:" .. method .. "(): Doesn't have a \"" .. script .. "\" script"
            ExpectFailure(Named, method, script, text:format("ScriptOwner"))
            ExpectFailure(Plain, method, script, text:format("Frame"))
        end
    end
"#;

fn probe_env() -> WowLuaEnv {
    let env = WowLuaEnv::new().unwrap();
    env.exec(PROBE).unwrap();
    env
}

#[test]
fn has_script_follows_the_native_list_of_the_type() {
    let env = probe_env();
    env.exec(TYPES).unwrap();
}

#[test]
fn script_names_ignore_case() {
    let env = probe_env();
    env.exec(ANY_CASE).unwrap();
}

#[test]
fn an_unsupported_script_raises_the_error_of_the_client() {
    let env = probe_env();
    let errors = match ACTIVE {
        ClientProfile::Retail | ClientProfile::Ptr | ClientProfile::WowForever => RETAIL_ERRORS,
        _ => CLASSIC_ERRORS,
    };
    env.exec(errors).unwrap();
}

/// `OnNoSuchScript` is in no client. The schema check of the loader names it;
/// the script check must not.
const XML: &str = r#"<Ui>
  <Frame name="ClickTemplate" virtual="true">
    <Scripts><OnClick>return</OnClick><OnShow>return</OnShow></Scripts>
  </Frame>
  <Frame name="ClickTop">
    <Scripts>
      <OnClick>return</OnClick>
      <OnHide>return</OnHide>
      <OnNoSuchScript>return</OnNoSuchScript>
    </Scripts>
    <Animations>
      <AnimationGroup parentKey="Fade">
        <Scripts><OnFinished>return</OnFinished><OnEvent>return</OnEvent></Scripts>
        <Alpha parentKey="Step" duration="1" fromAlpha="0" toAlpha="1">
          <Scripts><OnLoop>return</OnLoop><OnPlay>return</OnPlay></Scripts>
        </Alpha>
      </AnimationGroup>
    </Animations>
  </Frame>
  <Frame name="ClickChild" parent="UIParent" inherits="ClickTemplate"/>
  <Button name="ClickButton"><Scripts><OnClick>return</OnClick></Scripts></Button>
</Ui>"#;

const COLLECT_WARNINGS: &str = r#"
    C_CVar.SetCVar("enableSourceLocationLookup", "0")
    ScriptWarnings = {}
    local collector = CreateFrame("Frame")
    collector:RegisterEvent("LUA_WARNING")
    collector:SetScript("OnEvent", function(_, _, message)
        if message:find("Unknown script element", 1, true) then
            table.insert(ScriptWarnings, message)
        end
    end)
"#;

const XML_INSTALLS: &str = r#"
    assert(ClickTop:GetScript("OnHide"), "script after an unsupported one")
    assert(ClickChild:GetScript("OnShow"), "script of the template")
    assert(ClickButton:GetScript("OnClick"), "script of a button")
    assert(ClickTop.Fade:GetScript("OnFinished"), "script of a group")
    assert(ClickTop.Fade.Step:GetScript("OnPlay"), "script of an animation")
"#;

#[test]
fn xml_skips_an_unsupported_script_with_a_warning() {
    let env = probe_env();
    let root = tempfile::tempdir().expect("addon root");
    let toc = write_addon(root.path(), "ScriptSupport", "", &[("Frames.xml", XML)]);
    env.exec(COLLECT_WARNINGS).unwrap();
    wow_ui_sim::loader::load_addon(&env.loader_env(), &toc).expect("load fixture");
    env.exec(XML_INSTALLS).unwrap();
    env.fire_on_update(0.016).expect("drain warnings");
    let warnings: String = env
        .eval("table.sort(ScriptWarnings); return table.concat(ScriptWarnings, '\\n')")
        .unwrap();
    let prefix = match ACTIVE {
        ClientProfile::Retail | ClientProfile::Ptr | ClientProfile::WowForever => "",
        _ => "Frame ",
    };
    let expected = [
        "Alpha: Unknown script element OnLoop",
        "AnimationGroup: Unknown script element OnEvent",
        "ClickChild: Unknown script element OnClick",
        "ClickTop: Unknown script element OnClick",
    ]
    .map(|line| format!("{prefix}{line}"));
    assert_eq!(warnings, expected.join("\n"));
}

/// Each owner has its scripts in a form of its own: installed at once, by a generated chunk (the
/// inline body), from a template, and on an animation group.
const NAMED_HANDLERS: &str = r#"<Ui>
  <Script>
    function KnownHandler() end
    KnownMixin = { KnownMethod = function() end }
  </Script>
  <Frame name="NamedTemplate" virtual="true">
    <Scripts><OnShow method="NoTemplateMethod"/></Scripts>
  </Frame>
  <Frame name="NamedDirect" mixin="KnownMixin">
    <Scripts>
      <OnShow method="KnownMethod"/>
      <OnHide method="NoMethod"/>
      <OnEvent function="KnownHandler"/>
      <OnEnter function="NoFunction"/>
    </Scripts>
  </Frame>
  <Frame name="NamedChunk" mixin="KnownMixin">
    <Scripts>
      <OnLoad>local total = 0; for i = 1, 3 do total = total + i end; self.total = total</OnLoad>
      <OnShow method="KnownMethod"/>
      <OnHide method="NoMethod"/>
      <OnEvent function="KnownHandler"/>
      <OnEnter function="NoFunction"/>
    </Scripts>
    <Animations>
      <AnimationGroup parentKey="Fade"><Scripts><OnFinished function="NoFunction"/></Scripts></AnimationGroup>
    </Animations>
  </Frame>
  <Frame name="NamedChild" inherits="NamedTemplate"/>
</Ui>"#;

/// VERIFIED text on Retail, Forever and Mists, INFERRED on PTR, Era and Anniversary (clean-room
/// answers 38 and 446).
#[test]
fn a_missing_named_handler_warns() {
    let env = probe_env();
    let root = tempfile::tempdir().expect("addon root");
    let toc = write_addon(
        root.path(),
        "NamedHandlers",
        "",
        &[("Frames.xml", NAMED_HANDLERS)],
    );
    env.exec(&COLLECT_WARNINGS.replace(
        r#"message:find("Unknown script element", 1, true)"#,
        r#"message:find("Unknown %a+ %a+ in element")"#,
    ))
    .unwrap();
    wow_ui_sim::loader::load_addon(&env.loader_env(), &toc).expect("load fixture");
    env.fire_on_update(0.016).expect("drain warnings");
    let warnings: String = env
        .eval("table.sort(ScriptWarnings); return table.concat(ScriptWarnings, '\\n')")
        .unwrap();
    let expected = [
        "Frame AnimationGroup: Unknown function NoFunction in element OnFinished",
        "Frame NamedChild: Unknown method NoTemplateMethod in element OnShow",
        "Frame NamedChunk: Unknown function NoFunction in element OnEnter",
        "Frame NamedChunk: Unknown method NoMethod in element OnHide",
        "Frame NamedDirect: Unknown function NoFunction in element OnEnter",
        "Frame NamedDirect: Unknown method NoMethod in element OnHide",
    ];
    assert_eq!(warnings, expected.join("\n"));
}

const SECURE_NAMES: &str = r#"<Ui>
  <Script>
    SecureOnlyMixin = { isSecureMixin = true }
    function SecureOnlyHandler(self) self.handled = true end
  </Script>
  <Frame name="SecureNamesTemplate" virtual="true" mixin="SecureOnlyMixin">
    <Scripts><OnEvent function="SecureOnlyHandler"/></Scripts>
  </Frame>
</Ui>"#;

const ORDINARY_NAMES: &str = r#"<Ui>
  <Frame name="OrdinaryNames" mixin="SecureOnlyMixin">
    <Scripts><OnEvent function="SecureOnlyHandler"/></Scripts>
  </Frame>
  <Frame name="OrdinaryUser" inherits="SecureNamesTemplate"/>
</Ui>"#;

#[test]
fn only_secure_xml_finds_the_names_of_the_secure_environment() {
    let env = probe_env();
    let root = tempfile::tempdir().expect("addon root");
    for (name, header, xml) in [
        ("SecureNames", "## UseSecureEnvironment: 1\n", SECURE_NAMES),
        ("PlainNames", "", ORDINARY_NAMES),
    ] {
        let toc = write_addon(root.path(), name, header, &[("Frames.xml", xml)]);
        wow_ui_sim::loader::load_addon(&env.loader_env(), &toc).expect("load fixture");
    }
    env.exec(
        r#"
        assert(SecureOnlyHandler == nil and SecureOnlyMixin == nil, "the names are secure only")
        assert(OrdinaryNames:GetScript("OnEvent") == nil, "ordinary function")
        assert(OrdinaryNames.isSecureMixin == nil, "ordinary mixin")
        local later = CreateFrame("Frame", nil, UIParent, "SecureNamesTemplate")
        for name, frame in pairs({ loaded = OrdinaryUser, later = later }) do
            assert(frame:GetScript("OnEvent"), name .. " function")
            assert(frame.isSecureMixin, name .. " mixin")
        end
        "#,
    )
    .unwrap();
}
