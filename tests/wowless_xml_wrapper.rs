//! W13: XML inline-script wrapper text, per-handler argument lists and
//! immediate protected evaluation at wrap time.
#![cfg(any(
    feature = "client-retail",
    feature = "client-wowforever",
    feature = "client-wrath",
    feature = "client-mists",
    feature = "client-era",
    feature = "client-anniversary"
))]

use std::io::Write;

use wow_ui_sim::loader::load_addon;
use wow_ui_sim::lua_api::WowLuaEnv;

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

#[test]
fn xml_wrapper_comment_terminates_function_before_trailing_end() {
    let env = WowLuaEnv::new().unwrap();
    let _dir = load_xml_addon(
        &env,
        "W13Comment",
        r#"<Ui>
  <Script>Log = {}</Script>
  <Frame name="W13CommentFrame">
    <Scripts>
      <OnLoad>end, table.insert(Log, "wrapped")--</OnLoad>
    </Scripts>
  </Frame>
</Ui>"#,
    );
    env.exec(
        r#"
        assert(#Log == 1 and Log[1] == "wrapped", "immediate evaluation missing")
        local f = W13CommentFrame
        local h = f:GetScript("OnLoad")
        assert(type(h) == "function", "handler not installed")
        h(f)
        assert(#Log == 1, "handler body must be empty")
    "#,
    )
    .unwrap();
}

#[test]
fn xml_wrapper_immediate_evaluation_fires_per_inheritance_stage() {
    let env = WowLuaEnv::new().unwrap();
    let _dir = load_xml_addon(
        &env,
        "W13Stages",
        r#"<Ui>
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
</Ui>"#,
    );
    env.exec(
        r#"
        assert(table.concat(Log, ",") == "LOW,MEDIUM,HIGH,DIALOG",
          "got: " .. table.concat(Log, ","))
    "#,
    )
    .unwrap();
}

#[test]
fn xml_wrapper_immediate_evaluation_is_protected() {
    let env = WowLuaEnv::new().unwrap();
    let _dir = load_xml_addon(
        &env,
        "W13Protected",
        r#"<Ui>
  <Script>Log = {}</Script>
  <Frame name="W13ErrFrame">
    <Scripts>
      <OnLoad>end, error("wrap boom")--</OnLoad>
    </Scripts>
  </Frame>
  <Script>table.insert(Log, "after")</Script>
</Ui>"#,
    );
    env.exec(r#"assert(Log[1] == "after", "loading must continue past protected wrap error")"#)
        .unwrap();
}

#[test]
fn xml_wrapper_per_handler_argument_lists() {
    let env = WowLuaEnv::new().unwrap();
    let _dir = load_xml_addon(
        &env,
        "W13Args",
        r#"<Ui>
  <Script>Seen = {}</Script>
  <Frame name="W13AttrFrame">
    <Scripts>
      <OnAttributeChanged>Seen.name, Seen.value, Seen.isSelf = name, value, rawequal(self, W13AttrFrame)</OnAttributeChanged>
      <OnSizeChanged>Seen.w, Seen.h = newWidth, newHeight</OnSizeChanged>
    </Scripts>
  </Frame>
</Ui>"#,
    );
    env.exec(
        r#"
        W13AttrFrame:SetAttribute("flavor", 7)
        assert(Seen.isSelf and Seen.name == "flavor" and Seen.value == 7,
          "OnAttributeChanged args missing")
        W13AttrFrame:SetScript("OnSizeChanged", W13AttrFrame:GetScript("OnSizeChanged"))
        local h = W13AttrFrame:GetScript("OnSizeChanged")
        h(W13AttrFrame, 123, 45)
        assert(Seen.w == 123 and Seen.h == 45, "OnSizeChanged args missing")
    "#,
    )
    .unwrap();
}
