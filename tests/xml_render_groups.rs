//! `flattenRenderLayers` and `frameBuffer` XML attributes make render groups;
//! `toplevel` and `protected` take their value from templates in the same way.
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
    for (tag, attribute, setter) in [
        ("Flat", "flattenRenderLayers", "SetFlattensRenderLayers"),
        ("Buffer", "frameBuffer", "SetIsFrameBuffer"),
    ] {
        // An environment loads the addon `RenderGroups` only once.
        let env = WowLuaEnv::new().expect("environment");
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

#[test]
fn toplevel_takes_the_last_applied_value_and_protected_stays() {
    let env = WowLuaEnv::new().expect("environment");
    load_xml(
        &env,
        r#"<Frame name="TLBase" virtual="true" toplevel="true" protected="true"/>
<Frame name="TLSilent" virtual="true" inherits="TLBase"/>
<Frame name="TLNo" virtual="true" inherits="TLSilent" toplevel="false" protected="false"/>
<Frame name="TLOn" virtual="true" toplevel="true"/>
<Frame name="TLOff" virtual="true" toplevel="false"/>
<Frame name="TLHolder" virtual="true">
  <Frames><Frame parentKey="Child" toplevel="true"/></Frames>
</Frame>
<Frame name="TLXmlInherited" parent="UIParent" inherits="TLSilent"/>
<Frame name="TLXmlOverride" parent="UIParent" inherits="TLBase" toplevel="false"/>
<Frame name="TLXmlOffLast" parent="UIParent" inherits="TLOn, TLOff"/>
<Frame name="TLXmlOnLast" parent="UIParent" inherits="TLOff, TLOn"/>"#,
    );
    env.exec(
        r#"
        local function check(frame, toplevel, label)
            assert(frame:IsToplevel() == toplevel, label)
        end
        local function create(template)
            return CreateFrame('Frame', nil, UIParent, template)
        end
        check(TLXmlInherited, true, 'XML inherited')
        check(TLXmlOverride, false, 'XML instance false')
        check(TLXmlOffLast, false, 'XML list, false last')
        check(TLXmlOnLast, true, 'XML list, true last')
        check(create('TLSilent'), true, 'Lua inherited')
        check(create('TLNo'), false, 'Lua template false')
        check(create('TLOn, TLOff'), false, 'Lua list, false last')
        check(create('TLOff, TLOn'), true, 'Lua list, true last')
        check(create('TLHolder').Child, true, 'template child')
        assert(create('TLNo'):IsProtected(), 'a later false keeps protected')
        "#,
    )
    .expect("toplevel and protected inheritance");
}

/// Clean-room answer 396: `textureSubLevel` of a layer is for its textures only.
#[test]
fn a_font_string_of_a_layer_with_a_sublevel_has_sublevel_zero() {
    let env = WowLuaEnv::new().expect("environment");
    load_xml(
        &env,
        r#"<Frame name="RSLayer" parent="UIParent"><Layers>
  <Layer level="ARTWORK" textureSubLevel="3">
    <FontString name="RSText"/>
    <Texture name="RSTexture"/>
  </Layer>
</Layers></Frame>"#,
    );
    let sublevels: (i32, i32) = env
        .eval("return (select(2, RSText:GetDrawLayer())), (select(2, RSTexture:GetDrawLayer()))")
        .expect("sublevels");
    assert_eq!(sublevels, (0, 3));
}

/// Clean-room answer 395, section 3. Each node applies `hidden`, then `toplevel`,
/// and the end of a creation does not raise.
#[test]
fn a_creation_raises_only_a_show_after_the_toplevel_flag() {
    let env = WowLuaEnv::new().expect("environment");
    load_xml(
        &env,
        r#"<Frame name="RVHidden" virtual="true" hidden="true"/>
<Frame name="RVHiddenTop" virtual="true" hidden="true" toplevel="true">
  <Frames><Frame name="$parentChild" toplevel="true" frameStrata="HIGH"/></Frames>
</Frame>
<Frame name="RVLateTop" virtual="true" inherits="RVHidden" hidden="false" toplevel="true"/>
<Frame name="RVHolder" virtual="true">
  <Frames><Frame parentKey="Late" inherits="RVHidden" hidden="false" toplevel="true"/></Frames>
</Frame>
<Frame name="RVShownAgain" parent="UIParent" inherits="RVHiddenTop" hidden="false"/>
<Frame name="RVPlain" parent="UIParent" toplevel="true"/>
<Frame name="RVLateOwn" parent="UIParent" inherits="RVHidden" hidden="false" toplevel="true"/>
<Frame name="RVLateTemplate" parent="UIParent" inherits="RVLateTop"/>
<Frame name="RVLateChild" parent="UIParent" inherits="RVHolder"/>
<Frame name="RVOnLoad" parent="UIParent" toplevel="true">
  <Scripts><OnLoad>self:Hide() self:Show()</OnLoad></Scripts>
</Frame>
<Frame name="RVHiddenParent" parent="UIParent" hidden="true">
  <Frames><Frame name="RVBelowHidden" toplevel="true"/></Frames>
</Frame>"#,
    );
    env.exec(
        r#"
        local function raised(frame) return frame:GetRaisedFrameLevel() end
        assert(raised(RVShownAgainChild) > 0, 'the child shows first')
        assert(raised(RVShownAgain) > raised(RVShownAgainChild), 'hidden=false over a template')
        assert(RVPlain:IsToplevel() and raised(RVPlain) == 0, 'shown from the start')
        assert(RVLateOwn:IsToplevel() and raised(RVLateOwn) == 0, 'flag of the element')
        assert(RVLateTemplate:IsToplevel() and raised(RVLateTemplate) == 0, 'flag of the last template')
        assert(RVLateChild.Late:IsToplevel() and raised(RVLateChild.Late) == 0, 'template child')
        assert(raised(CreateFrame('Frame', nil, UIParent, 'RVLateTop')) == 0, 'CreateFrame')
        assert(raised(RVOnLoad) > 0, 'Hide and Show in OnLoad')
        assert(raised(RVBelowHidden) == 0, 'below a hidden parent')
        RVHiddenParent:Show()
        assert(raised(RVBelowHidden) > 0, 'the parent shows')
        "#,
    )
    .expect("raised values after creation");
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
