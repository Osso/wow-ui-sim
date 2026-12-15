#![cfg(any(feature = "client-retail", feature = "client-wowforever"))]

use wow_ui_sim::loader::load_addon;
use wow_ui_sim::lua_api::WowLuaEnv;

const XML: &str = r#"<Ui>
  <Frame name="Regions" parent="UIParent">
    <Layers><Layer level="ARTWORK">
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
        local frame = Regions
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
