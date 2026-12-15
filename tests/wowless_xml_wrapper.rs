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
    <Scripts><OnLoad>end, table.insert(Log, "LOW")--</OnLoad></Scripts>
  </Frame>
  <Frame name="ST2" frameStrata="MEDIUM" virtual="true">
    <Scripts><OnLoad>end, table.insert(Log, "MEDIUM")--</OnLoad></Scripts>
  </Frame>
  <Frame name="ST3" frameStrata="HIGH" virtual="true" inherits="ST2">
    <Scripts><OnLoad>end, table.insert(Log, "HIGH")--</OnLoad></Scripts>
  </Frame>
  <Frame name="W13StrataFrame" frameStrata="DIALOG" inherits="ST1,ST3">
    <Scripts><OnLoad>end, table.insert(Log, "DIALOG")--</OnLoad></Scripts>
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
