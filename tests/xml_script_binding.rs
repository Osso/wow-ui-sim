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

/// The attributes and flags of an element follow its templates, whose children do not see them yet.
#[test]
fn the_attributes_and_flags_of_the_element_come_after_its_templates() {
    let env = load(
        r#"<Ui>
  <Script>
    Seen, Changes = {}, 0
    OrderMixin = { OnAttributeChanged = function() Changes = Changes + 1 end }
    function OrderLook(self)
      local parent = self:GetParent()
      Seen[#Seen + 1] = tostring(parent:GetAttribute("base")) .. "," .. tostring(parent:GetAttribute("own"))
        .. "," .. tostring(parent:IsMovable())
    end
  </Script>
  <Frame name="OrderTemplate" mixin="OrderMixin" virtual="true">
    <Attributes><Attribute name="base" type="number" value="1"/></Attributes>
    <Frames><Frame><Scripts><OnLoad function="OrderLook"/></Scripts></Frame></Frames>
    <Scripts><OnAttributeChanged method="OnAttributeChanged"/></Scripts>
  </Frame>
  <Frame name="OrderDirect" parent="UIParent" inherits="OrderTemplate" movable="true"/>
  <Frame name="OrderChunk" parent="UIParent" inherits="OrderTemplate" movable="true">
    <Attributes><Attribute name="own" type="number" value="2"/></Attributes>
  </Frame>
  <Frame name="OrderOuterTemplate" virtual="true">
    <Frames>
      <Frame parentKey="Child" inherits="OrderTemplate" movable="true">
        <Attributes><Attribute name="own" type="number" value="2"/></Attributes>
      </Frame>
    </Frames>
  </Frame>
  <Frame name="OrderOuter" parent="UIParent" inherits="OrderOuterTemplate"/>
</Ui>"#,
    );
    let (seen, changes): (String, i32) =
        env.eval("return table.concat(Seen, ' '), Changes").unwrap();
    assert_eq!(
        (seen.as_str(), changes),
        ("1,nil,false 1,nil,false 1,nil,false", 0)
    );
    env.exec(
        r#"for _, frame in ipairs({ OrderChunk, OrderOuter.Child }) do
            assert(frame:GetAttribute("own") == 2 and frame:IsMovable())
        end
        assert(OrderDirect:IsMovable())"#,
    )
    .unwrap();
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

/// `BindingDirect` installs at once. The inline body sends `BindingChunk` through a generated chunk.
fn binding_frames(scripts: &str) -> String {
    format!(
        r#"<Frame name="BindingDirect" inherits="BindingTemplate" mixin="BindingMixin"><Scripts>{scripts}</Scripts></Frame>
  <Frame name="BindingChunk" inherits="BindingTemplate" mixin="BindingMixin">
    <Scripts><OnLoad>local total = 0; for i = 1, 3 do total = total + i end; self.total = total</OnLoad>{scripts}</Scripts>
  </Frame>"#
    )
}

fn check_both(xml: &str, check: &str) {
    load(xml)
        .exec(&format!(
            "for _, frame in ipairs({{ BindingDirect, BindingChunk }}) do {check} end"
        ))
        .unwrap();
}

#[test]
fn a_script_keeps_the_function_of_the_installation() {
    let xml = format!(
        r#"<Ui>
  <Script>
    function BindingGlobal() end
    BindingMixin = {{ Kept = function() end }}
    KeptGlobal, KeptMethod = BindingGlobal, BindingMixin.Kept
  </Script>
  <Frame name="BindingTemplate" virtual="true"/>
  {}
  <Script>
    function BindingGlobal() end
    function LateGlobal() end
    for _, frame in ipairs({{ BindingDirect, BindingChunk }}) do
      frame.Kept = function() end
      frame.Late = function() end
    end
  </Script>
</Ui>"#,
        binding_frames(
            r#"<OnShow method="Kept"/><OnHide method="Late"/>
      <OnEvent function="BindingGlobal"/><OnEnter function="LateGlobal"/>"#
        )
    );
    check_both(
        &xml,
        r#"assert(frame:GetScript("OnShow") == KeptMethod)
        assert(frame:GetScript("OnEvent") == KeptGlobal)
        assert(frame:GetScript("OnHide") == nil and frame:GetScript("OnEnter") == nil)"#,
    );
}

#[test]
fn a_failed_lookup_removes_the_handler_of_the_template() {
    let xml = format!(
        r#"<Ui>
  <Script>
    function BindingGlobal() end
    BindingMixin = {{}}
  </Script>
  <Frame name="BindingTemplate" virtual="true">
    <Scripts>
      <OnShow function="BindingGlobal"/><OnHide function="BindingGlobal"/>
      <OnEnter function="BindingGlobal"/><OnLeave function="BindingGlobal"/>
    </Scripts>
  </Frame>
  {}
</Ui>"#,
        binding_frames(
            r#"<OnShow method="Missing"/><OnHide function="Missing" inherit="prepend"/>
      <OnEnter method="Missing" inherit="append"/>"#
        )
    );
    check_both(
        &xml,
        r#"for _, script in ipairs({ "OnShow", "OnHide", "OnEnter" }) do
            assert(frame:GetScript(script) == nil, script)
        end
        assert(frame:GetScript("OnLeave") == BindingGlobal)"#,
    );
}

#[test]
fn a_function_name_is_a_raw_read_and_a_method_name_is_not() {
    let xml = format!(
        r#"<Ui>
  <Script>
    BindingMixin = {{}}
    setmetatable(_G, {{ __index = function(_, key) if key == "IndexedGlobal" then return print end end }})
  </Script>
  <Frame name="BindingTemplate" virtual="true"/>
  {}
  <Script>setmetatable(_G, nil)</Script>
</Ui>"#,
        binding_frames(r#"<OnShow method="Hide"/><OnEnter function="IndexedGlobal"/>"#)
    );
    check_both(
        &xml,
        r#"assert(frame:GetScript("OnShow") == frame.Hide)
        assert(frame:GetScript("OnEnter") == nil)"#,
    );
}
