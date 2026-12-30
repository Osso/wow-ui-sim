#![cfg(any(feature = "client-retail", feature = "client-wowforever"))]

use wow_ui_sim::loader::load_addon;
use wow_ui_sim::lua_api::WowLuaEnv;

const XML: &str = r#"<Ui>
  <Frame name="InnerT" virtual="true"><Frames><Frame>
    <Layers><Layer><Texture parentKey="Icon" parentArray="Pieces"/></Layer></Layers>
  </Frame></Frames></Frame>
  <Frame name="OuterT" virtual="true"><Scripts><OnLoad>
    self.Icon = 17
    self.Inner = CreateFrame('Frame', nil, self, 'InnerT')
  </OnLoad></Scripts></Frame>
  <Frame name="Host" parent="UIParent"><Frames><Frame parentKey="Child">
    <Layers><Layer><Texture name="Actual" parentKey="Icon"/><Texture name="$parentIcon"/></Layer></Layers>
  </Frame></Frames></Frame>
  <Button name="MovedButton" parent="UIParent">
    <ButtonText><Scripts><OnLoad>self:SetParent(nil)</OnLoad></Scripts></ButtonText>
  </Button>
  <Frame name="RegionTemplate" virtual="true"><Layers><Layer level="ARTWORK">
    <Texture name="$parentIcon"/>
    <Texture parentKey="Glow"><Anchors><Anchor point="CENTER" relativeKey="$parent.Icon"/></Anchors></Texture>
  </Layer></Layers></Frame>
  <Frame name="Regions" parent="UIParent">
    <Frames><Frame parentKey="Child" inherits="RegionTemplate"/></Frames>
    <Layers><Layer level="ARTWORK">
      <FontString name="KeepFS" parentKey="Keep" text="keep"/>
      <FontString name="OtherFS" text="other"><Scripts><OnLoad>self[0] = self:GetParent().Keep[0]</OnLoad></Scripts></FontString>
      <Texture parentKey="Flash">
        <Animations><AnimationGroup parentKey="Pulse"><Alpha/></AnimationGroup></Animations>
      </Texture>
      <FontString parentKey="Label" text="Caption"/>
      <Texture parentArray="Pieces"><Anchors>
        <Anchor point="CENTER" relativeKey="$parent.Flash"/>
      </Anchors></Texture>
      <Texture name="$parent.__tex_42"/>
      <FontString name="$parent.__fs_7" text="Named"/>
    </Layer></Layers>
  </Frame>
</Ui>"#;

#[test]
fn anonymous_layer_regions_attach_without_leaking_global_names() {
    let env = WowLuaEnv::new().unwrap();
    let dir = tempfile::tempdir().unwrap();
    let toc = dir.path().join("LayerRegions.toc");
    std::fs::write(&toc, "## Title: LayerRegions\nRegions.xml\n").unwrap();
    std::fs::write(dir.path().join("Regions.xml"), XML).unwrap();
    load_addon(&env.loader_env(), &toc).unwrap();
    env.exec(
        r#"
        local outer = CreateFrame('Frame', 'Outer', UIParent, 'OuterT')
        assert(outer.Icon == 17 and outer.Pieces == nil)
        local wrapper = outer.Inner:GetChildren()
        assert(wrapper.Icon:GetParent() == wrapper and wrapper.Pieces[1] == wrapper.Icon)
        assert(outer.Inner.Icon == nil and outer.Inner.Pieces == nil)
        assert(Host.Child.Icon == Actual and HostIcon:GetParent() == Host.Child)
        assert(KeepFS:GetText() == 'keep')
        assert(MovedButton.Text ~= nil)
        local frame = Regions
        assert(frame.Child.Icon and frame.Child.Icon == RegionsIcon)
        -- $parentIcon has no parentKey, so "$parent.Icon" gives the last object that resolved (clean-room 176).
        assert(select(2,frame.Child.Glow:GetPoint()) == frame.Child)
        assert(frame.Label:GetText() == 'Caption')
        assert(#frame.Pieces == 1)
        local _, anchor = frame.Pieces[1]:GetPoint()
        assert(anchor == frame.Flash and frame.Flash.Pulse:GetParent() == frame.Flash)
        assert(_G['Regions.__tex_42']:GetParent() == frame)
        assert(_G['Regions.__fs_7']:GetText() == 'Named')
        local private = {[frame.Flash]=true,[frame.Label]=true,[frame.Pieces[1]]=true}
        for name,v in pairs(_G) do assert(not private[v],name) end
    "#,
    )
    .unwrap();
}
