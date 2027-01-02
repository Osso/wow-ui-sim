//! W13: XML inline-script wrapper text, per-handler argument lists and
//! immediate protected evaluation at wrap time (Retail + Forever only).
#![cfg(any(feature = "client-retail", feature = "client-wowforever"))]

use std::io::Write;

use wow_ui_sim::loader::load_addon;
use wow_ui_sim::lua_api::WowLuaEnv;

const COMMENT_XML: &str = r#"<Ui>
  <Script>Log = {}</Script>
  <Frame name="W13DockFrame">
    <Scripts><OnLoad>Dock = self -- margin
    </OnLoad></Scripts>
  </Frame>
  <Frame name="W13CommentFrame">
    <Scripts><OnLoad>end, table.insert(Log, "wrapped")--</OnLoad></Scripts>
  </Frame>
</Ui>"#;

const COMMENT_ASSERT: &str = r#"
    assert(Dock == W13DockFrame and Dock ~= nil, "source newline lost")
    assert(#Log == 1 and Log[1] == "wrapped", "immediate evaluation missing")
    local h = W13CommentFrame:GetScript("OnLoad")
    assert(type(h) == "function", "handler not installed")
    h(W13CommentFrame)
    assert(#Log == 1, "handler body must be empty")
"#;

const STAGES_XML: &str = r#"<Ui>
  <Script>Log = {}</Script>
  <Frame name="ST1" frameStrata="LOW" virtual="true">
    <Scripts><OnLoad>end, table.insert(Log, W13StrataFrame:GetFrameStrata())--</OnLoad></Scripts>
  </Frame>
  <Frame name="ST2" frameStrata="MEDIUM" virtual="true">
    <Scripts><OnLoad>end, table.insert(Log, W13StrataFrame:GetFrameStrata())--</OnLoad></Scripts>
  </Frame>
  <Frame name="ST3" frameStrata="HIGH" virtual="true" inherits="ST2">
    <Scripts><OnLoad>end, table.insert(Log, W13StrataFrame:GetFrameStrata())--</OnLoad></Scripts>
  </Frame>
  <Frame name="W13StrataFrame" frameStrata="DIALOG" inherits="ST1,ST3">
    <Scripts><OnLoad>end, table.insert(Log, W13StrataFrame:GetFrameStrata())--</OnLoad></Scripts>
  </Frame>
</Ui>"#;

const STAGES_ASSERT: &str = r#"
    assert(table.concat(Log, ",") == "LOW,MEDIUM,HIGH,DIALOG",
      "got: " .. table.concat(Log, ","))
"#;

const PROTECTED_XML: &str = r#"<Ui>
  <Script>Log = {}</Script>
  <Frame name="W13ErrFrame">
    <Scripts><OnLoad>end, error("wrap boom")--</OnLoad></Scripts>
  </Frame>
  <Script>table.insert(Log, "after")</Script>
</Ui>"#;

const PROTECTED_ASSERT: &str = r#"
    assert(Log[1] == "after", "loading must continue past protected wrap error")
"#;

const ARGS_XML: &str = r#"<Ui>
  <Script>Seen = {}</Script>
  <Frame name="W13AttrFrame">
    <Scripts>
      <OnAttributeChanged>Seen.name, Seen.value, Seen.isSelf = name, value, rawequal(self, W13AttrFrame)</OnAttributeChanged>
      <OnSizeChanged>Seen.w, Seen.h = w, h</OnSizeChanged>
    </Scripts>
  </Frame>
</Ui>"#;

const ARGS_ASSERT: &str = r#"
    W13AttrFrame:SetAttribute("flavor", 7)
    assert(Seen.isSelf and Seen.name == "flavor" and Seen.value == 7,
      "OnAttributeChanged args missing")
    local h = W13AttrFrame:GetScript("OnSizeChanged")
    h(W13AttrFrame, 123, 45)
    assert(Seen.w == 123 and Seen.h == 45, "OnSizeChanged args missing")
"#;

fn load_xml_addon(env: &WowLuaEnv, addon: &str, xml: &str) -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    let toc_path = dir.path().join(format!("{addon}.toc"));
    let xml_path = dir.path().join(format!("{addon}.xml"));
    let mut toc = std::fs::File::create(&toc_path).unwrap();
    writeln!(toc, "## Title: {addon}").unwrap();
    writeln!(toc, "{addon}.xml").unwrap();
    drop(toc);
    std::fs::write(&xml_path, xml).unwrap();
    load_addon(&env.loader_env(), &toc_path).unwrap();
    dir
}

fn load_and_assert(addon: &str, xml: &str, assert_lua: &str) {
    let env = WowLuaEnv::new().unwrap();
    let _dir = load_xml_addon(&env, addon, xml);
    env.exec(assert_lua).unwrap();
}

#[test]
fn xml_wrapper_comment_terminates_function_before_trailing_end() {
    load_and_assert("W13Comment", COMMENT_XML, COMMENT_ASSERT);
}

#[test]
fn xml_wrapper_immediate_evaluation_fires_per_inheritance_stage() {
    load_and_assert("W13Stages", STAGES_XML, STAGES_ASSERT);
}

#[test]
fn xml_wrapper_immediate_evaluation_is_protected() {
    load_and_assert("W13Protected", PROTECTED_XML, PROTECTED_ASSERT);
}

#[test]
fn xml_wrapper_per_handler_argument_lists() {
    load_and_assert("W13Args", ARGS_XML, ARGS_ASSERT);
}

const SECURE_ENV_XML: &str = r#"<Ui>
  <Frame name="T" virtual="true">
    <Scripts><OnLoad>self.hit = 1 + 2</OnLoad></Scripts>
  </Frame>
  <ScopedModifier scriptsUseGivenEnv="true">
    <Frame name="F" parent="UIParent" inherits="T"/>
  </ScopedModifier>
</Ui>"#;

const SECURE_ENV_ASSERT: &str = r#"
    local handler = F:GetScript("OnLoad")
    assert(type(handler) == "function", "OnLoad handler not installed under scoped fenv")
    assert(F:GetName() == "F", "frame identity mismatch: " .. tostring(F:GetName()))
    handler(F)
    assert(F.hit == 3, "inline handler under scoped fenv: " .. tostring(F.hit))
"#;

/// Reviewer repro (1): inline body in a virtual template inherited under a
/// scoped environment must not look up the private helper as a global.
#[test]
fn xml_wrapper_inline_body_works_under_scoped_scripts_env() {
    let env = WowLuaEnv::new().unwrap();
    let dir = tempfile::tempdir().unwrap();
    let toc_path = dir.path().join("W13Secure.toc");
    let xml_path = dir.path().join("W13Secure.xml");
    let mut toc = std::fs::File::create(&toc_path).unwrap();
    writeln!(toc, "## Title: W13Secure").unwrap();
    writeln!(toc, "## UseSecureEnvironment: 1").unwrap();
    writeln!(toc, "W13Secure.xml").unwrap();
    drop(toc);
    std::fs::write(&xml_path, SECURE_ENV_XML).unwrap();
    load_addon(&env.loader_env(), &toc_path).unwrap();
    env.exec(SECURE_ENV_ASSERT).unwrap();
}

const METHOD_PING_XML: &str = r#"<Ui>
  <Script>
    PingCalls = 0
    PingMixin = {}
    function PingMixin:Ping() PingCalls = PingCalls + 1 end
  </Script>
  <Frame name="T" virtual="true" mixin="PingMixin">
    <Scripts><OnEnter method="Ping" intrinsicOrder="precall"/></Scripts>
  </Frame>
  <Frame name="F" parent="UIParent" inherits="T">
    <Scripts><OnEnter method="Ping" function="" intrinsicOrder="precall"/></Scripts>
  </Frame>
</Ui>"#;

const METHOD_PING_ASSERT: &str = r#"
    local precall = F:GetScript("OnEnter", 0)
    assert(type(precall) == "function", "slow path cleared method precall")
    assert(F:GetName() == "F", "frame identity mismatch: " .. tostring(F:GetName()))
    precall(F)
    assert(PingCalls == 1, "method precall not callable: " .. tostring(PingCalls))
"#;

/// Reviewer repro (2): slow path must keep the method binding when the
/// redeclaration also carries an empty `function` attribute.
#[test]
fn xml_wrapper_method_redeclaration_with_empty_function_keeps_precall() {
    load_and_assert("W13MethodPing", METHOD_PING_XML, METHOD_PING_ASSERT);
}

const UPVALUE_CLOSE_XML: &str = r#"<Ui>
  <Script>
    W13Fail = function()
      local n = 17
      readBack = function() return n end
      error("wrap boom " .. debugstack())
    end
    seterrorhandler(function(msg)
      local a, b, c, d = 0, 0, 0, 0
      observed = readBack()
    end)
  </Script>
  <Frame name="W13UpvalueFrame">
    <Scripts><OnLoad>end, W13Fail()--</OnLoad></Scripts>
  </Frame>
</Ui>"#;

const UPVALUE_CLOSE_ASSERT: &str = r#"
    assert(observed == 17, "failed-call upvalue not closed: " .. tostring(observed))
"#;

/// Reviewer repro (3): protected wrapper evaluation closes upvalues of the
/// failed call before the error handler reads them.
#[test]
fn xml_wrapper_failed_evaluation_closes_upvalues() {
    load_and_assert("W13Upvalue", UPVALUE_CLOSE_XML, UPVALUE_CLOSE_ASSERT);
}

const PARAM_VALUE_XML: &str = r#"<Ui>
  <Script>value = 99</Script>
  <Frame name="T" virtual="true">
    <Scripts><OnAttributeChanged>self.seen = value</OnAttributeChanged></Scripts>
  </Frame>
  <Frame name="F" parent="UIParent" inherits="T"/>
</Ui>"#;

const PARAM_VALUE_ASSERT: &str = r#"
    F:SetAttribute("flavor", 7)
    assert(F.seen == 7, "fast path read global value: " .. tostring(F.seen))
"#;

/// Reviewer repro (4): fast-path virtual body must bind the handler
/// parameter `value`, not the global of the same name.
#[test]
fn xml_wrapper_fast_path_binds_handler_parameter_not_global() {
    load_and_assert("W13ParamValue", PARAM_VALUE_XML, PARAM_VALUE_ASSERT);
    let parent_body = PARAM_VALUE_XML.replace("self.seen", "self:GetParent().seen");
    let parent_check = PARAM_VALUE_ASSERT.replace("F.seen", "F:GetParent().seen");
    load_and_assert("W13ParentValue", &parent_body, &parent_check);
}

#[test]
fn xml_wrapper_keeps_continuations_and_parameter_writes_in_one_handler() {
    let xml = r#"<Ui><Frame name="T" virtual="true"><Scripts>
        <OnLoad>self.seen =
            self:GetName()</OnLoad>
        <OnEvent>event = ...; self.seen = event</OnEvent>
    </Scripts></Frame></Ui>"#;
    let check = r#"
        local f = CreateFrame('Frame', 'F', UIParent, 'T')
        assert(f.seen == 'F')
        f:GetScript('OnEvent')(f, 'UNIT_HEALTH', 'player')
        assert(f.seen == 'player')
    "#;
    load_and_assert("W13Continuations", xml, check);
}

const LOCAL_COPY_XML: &str = r#"<Ui>
  <Script>W13Copy = 99</Script>
  <Frame name="T" virtual="true">
    <Scripts><OnAttributeChanged>local W13Copy = value; self.seen = W13Copy</OnAttributeChanged></Scripts>
  </Frame>
  <Frame name="F" parent="UIParent" inherits="T"/>
</Ui>"#;

const LOCAL_COPY_ASSERT: &str = r#"
    F:SetAttribute("flavor", 7)
    assert(F.seen == 7, "fast path read global W13Copy: " .. tostring(F.seen))
"#;

/// Reviewer repro (5): a local declared in one sequence part and read in
/// a later part must bind the local, not the global of the same name.
#[test]
fn xml_wrapper_fast_path_binds_earlier_local_not_global() {
    load_and_assert("W13LocalCopy", LOCAL_COPY_XML, LOCAL_COPY_ASSERT);
}

const WRAP_ERROR_XML: &str = r#"<Ui>
  <Script>
    Log = {}
    seterrorhandler(function(msg) table.insert(Log, msg) end)
  </Script>
  <Frame name="T" virtual="true">
    <Scripts><OnLoad>end, error("wrap boom")-- owner = self</OnLoad></Scripts>
  </Frame>
  <Frame name="F" parent="UIParent" inherits="T"/>
  <Script>table.insert(Log, "after")</Script>
</Ui>"#;

const WRAP_ERROR_ASSERT: &str = r#"
    assert(Log[#Log] == "after", "loading must continue past wrap error")
    assert(#Log == 3, "expected the wrap error and the nil OnLoad call, got " .. #Log)
    assert(string.find(Log[1], "wrap boom", 1, true), "wrap error not reported: " .. tostring(Log[1]))
    assert(Log[2] == "attempt to call a nil value", "nil OnLoad call not reported: " .. tostring(Log[2]))
    assert(F:GetScript("OnLoad") == nil, "failed wrap must not install a handler")
"#;

/// Reviewer repro (6): immediate evaluation in the fast template path
/// is protected; the error is reported and loading continues. The client then
/// calls the missing handler, as in `error_handler_semantics` (ad384657b6).
#[test]
fn xml_wrapper_fast_path_wrap_error_is_reported_not_raised() {
    load_and_assert("W13WrapError", WRAP_ERROR_XML, WRAP_ERROR_ASSERT);
}
