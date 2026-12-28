//! How the scripts of an XML frame find their functions. Contract: docs/specs/script-support.md.

use crate::common::wowless_loader_fixture::write_addon;
use wow_ui_sim::lua_api::WowLuaEnv;

fn load(xml: &str) -> WowLuaEnv {
    let env = WowLuaEnv::new().expect("env");
    let root = tempfile::tempdir().expect("addon root");
    let toc = write_addon(root.path(), "ScriptBinding", "", &[("Frames.xml", xml)]);
    wow_ui_sim::loader::load_addon(&env.loader_env(), &toc).expect("load fixture");
    env
}

/// One element of each install path: direct, generated chunk (the inline body), and child of a
/// template. The child frame of the template calls a method of its parent in its `OnLoad`.
const OWN_MIXIN: &str = r#"<Ui>
  <Script>
    Log = {}
    TemplateMixin = { OnLoad = function(self) Log[#Log + 1] = self.tag .. ":template" end }
    OwnMixin = {
      OnLoad = function(self) Log[#Log + 1] = self.tag .. ":own" end,
      Register = function(self) Log[#Log + 1] = "child" end,
    }
    DirectMixin = { tag = "direct" }
    ChunkMixin = { tag = "chunk" }
    ChildMixin = { tag = "inner" }
  </Script>
  <Frame name="OwnMixinTemplate" mixin="TemplateMixin" virtual="true">
    <Scripts><OnLoad method="OnLoad"/></Scripts>
    <Frames>
      <Frame><Scripts><OnLoad>self:GetParent():Register()</OnLoad></Scripts></Frame>
    </Frames>
  </Frame>
  <Frame name="OwnDirect" parent="UIParent" inherits="OwnMixinTemplate" mixin="OwnMixin, DirectMixin"/>
  <Frame name="OwnChunk" parent="UIParent" inherits="OwnMixinTemplate" mixin="OwnMixin, ChunkMixin">
    <Scripts><OnShow>local total = 0; for i = 1, 3 do total = total + i end; self.total = total</OnShow></Scripts>
  </Frame>
  <Frame name="OwnOuterTemplate" virtual="true">
    <Frames><Frame inherits="OwnMixinTemplate" mixin="OwnMixin, ChildMixin"/></Frames>
  </Frame>
  <Frame name="OwnOuter" parent="UIParent" inherits="OwnOuterTemplate"/>
</Ui>"#;

#[test]
fn the_mixin_of_the_element_is_there_before_the_scripts_and_children_of_its_templates() {
    let log: String = load(OWN_MIXIN)
        .eval("return table.concat(Log, ' ')")
        .unwrap();
    assert_eq!(log, "child direct:own child chunk:own child inner:own");
}

#[test]
fn a_key_value_replaces_the_mixin_field_of_the_same_node() {
    let env = load(
        r#"<Ui>
  <Script>SameKeyMixin = { size = "mixin" }</Script>
  <Frame name="SameKeyTop" mixin="SameKeyMixin">
    <KeyValues><KeyValue key="size" value="key value"/></KeyValues>
  </Frame>
  <Frame name="SameKeyTemplate" virtual="true">
    <Frames>
      <Frame parentKey="Child" mixin="SameKeyMixin">
        <KeyValues><KeyValue key="size" value="key value"/></KeyValues>
      </Frame>
    </Frames>
  </Frame>
  <Frame name="SameKeyOuter" inherits="SameKeyTemplate"/>
</Ui>"#,
    );
    let sizes: (String, String) = env
        .eval("return SameKeyTop.size, SameKeyOuter.Child.size")
        .unwrap();
    assert_eq!(sizes, ("key value".to_owned(), "key value".to_owned()));
}
