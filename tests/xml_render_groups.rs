//! `flattenRenderLayers` and `frameBuffer` XML attributes make render groups.
//! Contract: docs/specs/toplevel-render-groups.md

use wow_ui_sim::loader::load_addon;
use wow_ui_sim::lua_api::WowLuaEnv;

/// The child uses the parent level, so only a group keeps its texture apart.
const UNGROUPED: [&str; 3] = ["Low", "ChildMid", "High"];
/// At an equal strata, raised value and level a group is below the regions of
/// all other frames.
#[cfg(not(feature = "client-wrath"))]
const GROUPED: [&str; 3] = ["ChildMid", "Low", "High"];

fn xml_tree(name: &str, child_attributes: &str) -> String {
    format!(
        r#"<Frame name="{name}" parent="UIParent">
  <Size x="40" y="40"/>
  <Anchors><Anchor point="CENTER"/></Anchors>
  <Layers>
    <Layer level="BACKGROUND"><Texture name="$parentLow" setAllPoints="true"/></Layer>
    <Layer level="OVERLAY"><Texture name="$parentHigh" setAllPoints="true"/></Layer>
  </Layers>
  <Frames>
    <Frame name="$parentChild" useParentLevel="true" setAllPoints="true" {child_attributes}>
      <Layers><Layer level="ARTWORK"><Texture name="$parentMid" setAllPoints="true"/></Layer></Layers>
    </Frame>
  </Frames>
</Frame>"#
    )
}

fn load_xml(env: &WowLuaEnv, body: &str) {
    let dir = tempfile::tempdir().expect("addon directory");
    let addon = dir.path().join("RenderGroups");
    std::fs::create_dir(&addon).expect("addon folder");
    std::fs::write(addon.join("RenderGroups.toc"), "RenderGroups.xml\n").expect("toc");
    let xml = format!("<Ui>\n{body}\n</Ui>\n");
    std::fs::write(addon.join("RenderGroups.xml"), xml).expect("xml");
    load_addon(&env.loader_env(), &addon.join("RenderGroups.toc")).expect("addon load");
}

fn lua_tree(env: &WowLuaEnv, name: &str, child_setup: &str) {
    env.exec(&format!(
        r#"
        local parent = CreateFrame('Frame', '{name}', UIParent)
        parent:SetSize(40, 40)
        parent:SetPoint('CENTER')
        parent:CreateTexture('{name}Low', 'BACKGROUND'):SetAllPoints()
        parent:CreateTexture('{name}High', 'OVERLAY'):SetAllPoints()
        local child = CreateFrame('Frame', '{name}Child', parent)
        child:SetAllPoints()
        child:SetUsingParentLevel(true)
        {child_setup}
        child:CreateTexture('{name}ChildMid', 'ARTWORK'):SetAllPoints()
        "#
    ))
    .expect("Lua tree");
}

/// The textures of the tree `name`, bottom to top, without the prefix.
fn texture_order(env: &WowLuaEnv, name: &str) -> Vec<String> {
    let mut state = env.state().borrow_mut();
    let buckets = state.get_strata_buckets().expect("strata buckets");
    let order: Vec<u64> = buckets.iter().flatten().copied().collect();
    order
        .iter()
        .filter_map(|&id| state.widgets.get(id)?.name.as_deref()?.strip_prefix(name))
        .filter(|suffix| UNGROUPED.contains(suffix))
        .map(str::to_string)
        .collect()
}

#[test]
fn child_without_the_attributes_is_not_a_group() {
    let env = WowLuaEnv::new().expect("environment");
    load_xml(&env, &xml_tree("RGPlainXml", ""));
    lua_tree(&env, "RGPlainLua", "");

    assert_eq!(texture_order(&env, "RGPlainXml"), UNGROUPED);
    assert_eq!(texture_order(&env, "RGPlainLua"), UNGROUPED);
}

#[cfg(not(feature = "client-wrath"))]
#[test]
fn xml_and_lua_give_the_same_order() {
    let env = WowLuaEnv::new().expect("environment");
    for (tag, attribute, setter) in [
        ("Flat", "flattenRenderLayers", "SetFlattensRenderLayers"),
        ("Buffer", "frameBuffer", "SetIsFrameBuffer"),
    ] {
        let (xml, lua) = (format!("RG{tag}Xml"), format!("RG{tag}Lua"));
        load_xml(&env, &xml_tree(&xml, &format!(r#"{attribute}="true""#)));
        lua_tree(&env, &lua, &format!("child:{setter}(true)"));

        assert_eq!(texture_order(&env, &xml), GROUPED, "{attribute} in XML");
        assert_eq!(texture_order(&env, &lua), GROUPED, "{setter}");
    }
}

#[cfg(not(feature = "client-wrath"))]
#[test]
fn templates_give_the_attributes_and_false_overrides_true() {
    let env = WowLuaEnv::new().expect("environment");
    load_xml(
        &env,
        r#"<Frame name="RGBase" virtual="true" flattenRenderLayers="true" frameBuffer="true"/>
<Frame name="RGSilent" virtual="true" inherits="RGBase"/>
<Frame name="RGNoFlat" virtual="true" inherits="RGSilent" flattenRenderLayers="false"/>
<Frame name="RGXmlInherited" parent="UIParent" inherits="RGSilent"/>
<Frame name="RGXmlOverride" parent="UIParent" inherits="RGBase" frameBuffer="false"/>
<Frame name="RGXmlHolder" parent="UIParent">
  <Frames><Frame name="$parentChild" inherits="RGNoFlat"/></Frames>
</Frame>"#,
    );
    env.exec(
        r#"
        local function check(frame, flatten, buffer, label)
            assert(frame:GetFlattensRenderLayers() == flatten, label .. ' flatten')
            assert(frame:IsFrameBuffer() == buffer, label .. ' buffer')
        end
        check(RGXmlInherited, true, true, 'XML inherited')
        check(RGXmlOverride, true, false, 'XML instance false')
        check(RGXmlHolderChild, false, true, 'XML child template false')
        check(CreateFrame('Frame', nil, UIParent, 'RGSilent'), true, true, 'Lua inherited')
        check(CreateFrame('Frame', nil, UIParent, 'RGNoFlat'), false, true, 'Lua template false')
        check(CreateFrame('Frame', nil, UIParent, 'RGBase, RGNoFlat'), false, true, 'Lua list')
        "#,
    )
    .expect("attribute inheritance");
}

#[cfg(feature = "client-wrath")]
#[test]
fn wrath_ignores_the_attributes() {
    let env = WowLuaEnv::new().expect("environment");
    let attributes = r#"flattenRenderLayers="true" frameBuffer="true""#;
    load_xml(&env, &xml_tree("RGWrathXml", attributes));

    assert_eq!(texture_order(&env, "RGWrathXml"), UNGROUPED);
    env.exec("assert(not RGWrathXmlChild:GetFlattensRenderLayers())")
        .expect("Wrath ignores flattenRenderLayers");
    env.exec("assert(not RGWrathXmlChild:IsFrameBuffer())")
        .expect("Wrath ignores frameBuffer");
}

#[cfg(feature = "client-retail")]
prefork_full_ui_case! {
fn stock_frames_carry_the_render_group_attributes(env: &WowLuaEnv) {
    env.exec(
        r#"
        assert(AutoCompleteBox:GetFlattensRenderLayers(), 'AutoCompleteBox flattenRenderLayers')
        assert(WorldMapFrame:IsFrameBuffer(), 'WorldMapFrame frameBuffer')
        "#,
    )
    .expect("stock XML attributes");
}
}
