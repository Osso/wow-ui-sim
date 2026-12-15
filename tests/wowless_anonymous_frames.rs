#![cfg(any(feature = "client-retail", feature = "client-wowforever"))]

use wow_ui_sim::loader::load_addon;
use wow_ui_sim::lua_api::WowLuaEnv;

const XML: &str = r#"<Ui>
  <Frame name="RowT" virtual="true"><Frames>
    <Frame name="$parentBefore" parentKey="Before"><Anchors><Anchor point="CENTER" relativeTo="$parentTarget"/></Anchors></Frame>
    <Frame name="$parentTarget" parentKey="Target"/>
    <Frame name="$parentAfter" parentKey="After"><Anchors><Anchor point="CENTER" relativeTo="$parentTarget"/></Anchors></Frame>
  </Frames></Frame>
  <Frame name="NamedHost" parent="UIParent">
    <Frames>
      <Frame parentKey="Direct"/>
      <Frame parentKey="Row" inherits="RowT"/>
      <Button parentKey="B"><NormalTexture parentKey="Icon"/></Button>
      <SimpleHTML parentKey="Help"><FontString inherits="GameFontNormal"/><Scripts><OnLoad>self.loaded=true</OnLoad></Scripts></SimpleHTML>
      <Frame parentKey="Scripted"><Scripts><OnLoad>self.loaded = 7</OnLoad></Scripts></Frame>
      <StatusBar parentKey="Status"><BarTexture parentKey="Fill"/></StatusBar>
      <StatusBar parentKey="Progress"><BarTexture name="$parentProgressFill" parentKey="Fill"/></StatusBar>
      <Frame name="__tpl_50123" parentKey="Explicit"/>
    </Frames>
  </Frame>
  <Frame name="AnonymousHost" virtual="true">
    <Layers><Layer level="ARTWORK"><Texture name="$parentMark"/></Layer></Layers>
    <Frames><Frame name="$parentLabel"/></Frames>
  </Frame>
  <Frame name="HostTemplate" virtual="true">
    <Frames><Frame parentKey="TemplateChild"><Frames><Frame name="$parentNested"/></Frames>
      <Scripts><OnLoad>
        local p=CreateFrame('Frame',nil,self)
        CreateFrame('Frame',nil,p):SetParentKey('TemplateChild',true)
      </OnLoad></Scripts>
    </Frame></Frames>
  </Frame>
</Ui>"#;

fn assert_anonymous_substitution(env: &WowLuaEnv) {
    env.exec(
        r#"
        local p = CreateFrame('Frame',nil,NamedHost)
        local child = CreateFrame('Frame',nil,p,'AnonymousHost')
        assert(NamedHostLabel:GetParent() == child and NamedHostMark:GetParent() == child)
        local root = CreateFrame('Frame',nil,nil,'AnonymousHost')
        assert(TopLabel:GetParent() == root and TopMark:GetParent() == root)
        local row = NamedHost.Row
        assert(row.Target and select(2,row.Before:GetPoint()) == row.Target)
        assert(select(2,row.After:GetPoint()) == row.Target)
    "#,
    )
    .unwrap();
}

#[test]
fn xml_children_keep_parent_identity_without_public_aliases() {
    let env = WowLuaEnv::new().unwrap();
    let dir = tempfile::tempdir().unwrap();
    let toc = dir.path().join("AnonymousFrames.toc");
    std::fs::write(&toc, "## Title: AnonymousFrames\nFrames.xml\n").unwrap();
    std::fs::write(dir.path().join("Frames.xml"), XML).unwrap();
    load_addon(&env.loader_env(), &toc).unwrap();
    assert_anonymous_substitution(&env);
    env.exec(
        r#"
        local host = CreateFrame('Frame','RuntimeHost',UIParent,'HostTemplate')
        assert(NamedHost.Explicit == __tpl_50123 and __tpl_50123 ~= nil)
        assert(NamedHost.Direct:GetParent() == NamedHost and NamedHost.Scripted.loaded == 7)
        assert(NamedHost.B.Icon and NamedHost.B.Icon == NamedHost.B:GetNormalTexture())
        assert(NamedHost.Help.loaded)
        assert(host.TemplateChild:GetParent() == host)
        assert(RuntimeHostNested:GetParent() == host.TemplateChild)
        assert(NamedHost.Status.Fill:GetParent() == NamedHost.Status)
        local named = NamedHost.Progress.Fill
        assert(named:GetName() == 'NamedHostProgressFill' and _G[named:GetName()] == named)
        local anonymous = {[NamedHost.Direct]=true,[NamedHost.Scripted]=true,
            [host.TemplateChild]=true,[NamedHost.Status]=true,[NamedHost.Status.Fill]=true}
        for child in pairs(anonymous) do assert(child:GetName() == nil) end
        for name,object in pairs(_G) do assert(not anonymous[object],name) end
    "#,
    )
    .unwrap();
}
