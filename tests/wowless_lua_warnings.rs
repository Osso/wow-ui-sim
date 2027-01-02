//! Behavioral regressions for the LUA_WARNING compatibility model.
#![cfg(any(
    feature = "client-retail",
    feature = "client-wowforever",
    feature = "client-ptr"
))]

use std::path::PathBuf;
use tempfile::TempDir;
use wow_ui_sim::loader::{LoadResult, load_addon};
use wow_ui_sim::lua_api::WowLuaEnv;

struct Fixture {
    _root: TempDir,
    toc: PathBuf,
}

fn write_fixture(addon_name: &str, toc: &str, files: &[(&str, &str)]) -> Fixture {
    let root = tempfile::tempdir().expect("fixture tempdir");
    let addon_dir = root.path().join("AddOns").join(addon_name);
    std::fs::create_dir_all(&addon_dir).expect("fixture addon directory");
    for (relative, contents) in files {
        let path = addon_dir.join(relative);
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).expect("fixture parent directory");
        }
        std::fs::write(path, contents).expect("fixture file");
    }
    let toc_path = addon_dir.join(format!("{addon_name}.toc"));
    std::fs::write(&toc_path, toc).expect("fixture toc");
    Fixture {
        _root: root,
        toc: toc_path,
    }
}

fn load_fixture(env: &WowLuaEnv, fixture: &Fixture) -> LoadResult {
    load_addon(&env.loader_env(), &fixture.toc).expect("load warning fixture")
}

fn install_collector(env: &WowLuaEnv) {
    env.exec(
        r#"
        C_CVar.SetCVar("enableSourceLocationLookup", "0")
        CapturedWarnings = {}
        local collector = CreateFrame("Frame")
        collector:RegisterEvent("LUA_WARNING")
        collector:SetScript("OnEvent", function(_, event, message)
            if event == "LUA_WARNING" then
                table.insert(CapturedWarnings, message)
            end
        end)
        "#,
    )
    .expect("install warning collector");
}

fn captured(env: &WowLuaEnv) -> Vec<String> {
    let joined: String = env
        .eval(
            r#"
            local out = {}
            for index, value in ipairs(CapturedWarnings or {}) do
                out[index] = tostring(value)
            end
            return table.concat(out, "\n")
            "#,
        )
        .expect("read captured warnings");
    if joined.is_empty() {
        Vec::new()
    } else {
        joined.split('\n').map(str::to_owned).collect()
    }
}

fn drain_and_capture(env: &WowLuaEnv) -> Vec<String> {
    env.fire_on_update(0.016).expect("drain warnings");
    captured(env)
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
const VECTOR_GRAPHICS_XML: &str = r#"<Ui>
  <Texture name="VectorRegionDefaults" virtual="true"><Size x="21" y="13"/></Texture>
  <Texture name="VectorRegionAnchored" virtual="true">
    <Size x="21" y="13"/>
    <Anchors><Anchor point="LEFT" x="3"/></Anchors>
  </Texture>
  <Frame name="VectorRegionTemplate" virtual="true">
    <Layers>
      <Layer level="OVERLAY">
        <VectorGraphics name="$parentLogo" parentKey="Logo" parentArray="Marks">
          <Size x="37" y="19"/>
          <Anchors><Anchor point="CENTER" x="4" y="-6"/></Anchors>
        </VectorGraphics>
      </Layer>
      <Layer level="BACKGROUND">
        <VectorGraphics parentKey="Fill" parentArray="Marks" setAllPoints="true"/>
      </Layer>
      <Layer level="BORDER">
        <VectorGraphics parentKey="Inherited" inherits="VectorRegionDefaults">
          <Anchors><Anchor point="CENTER"/></Anchors>
        </VectorGraphics>
        <VectorGraphics parentKey="Filled" inherits="VectorRegionDefaults"/>
        <VectorGraphics parentKey="Anchored" inherits="VectorRegionAnchored"/>
        <Texture parentKey="InheritedTexture" inherits="VectorRegionDefaults">
          <Anchors><Anchor point="CENTER"/></Anchors>
        </Texture>
        <MaskTexture parentKey="InheritedMask" inherits="VectorRegionDefaults">
          <Anchors><Anchor point="CENTER"/></Anchors>
        </MaskTexture>
      </Layer>
    </Layers>
  </Frame>
  <Frame name="XmlVectorOwner" inherits="VectorRegionTemplate" parent="UIParent">
    <Size x="80" y="60"/>
    <Anchors><Anchor point="CENTER"/></Anchors>
    <Layers><Layer level="ARTWORK">
      <VectorGraphics parentKey="Direct"/>
    </Layer></Layers>
  </Frame>
</Ui>"#;

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
const VECTOR_GRAPHICS_ASSERTIONS: &str = r#"
        local owner = assert(XmlVectorOwner, 'XML frame did not load')
        local direct = assert(owner.Direct, 'missing directly declared VectorGraphics')
        assert(direct:GetObjectType() == 'VectorGraphics' and direct:GetParent() == owner)
        assert(direct:GetDrawLayer() == 'ARTWORK')
        local runtime = CreateFrame('Frame', 'LuaVectorOwner', UIParent, 'VectorRegionTemplate')
        for _, parent in ipairs({owner, runtime}) do
            local logo = assert(parent.Logo, 'missing inherited VectorGraphics')
            assert(logo == _G[parent:GetName() .. 'Logo'])
            assert(logo:GetObjectType() == 'VectorGraphics' and logo:GetParent() == parent)
            assert(logo:GetDrawLayer() == 'OVERLAY')
            assert(logo:GetNumPoints() == 1, 'explicit anchor must not get default corners')
            assert(logo:GetWidth() == 37 and logo:GetHeight() == 19)
            local point, target, _, x, y = logo:GetPoint()
            assert(point == 'CENTER' and target == parent and x == 4 and y == -6)
            local fill = assert(parent.Fill)
            assert(fill:GetName() == nil and fill:GetDrawLayer() == 'BACKGROUND')
            assert(fill:GetNumPoints() == 2 and #parent.Marks == 2)
            assert(parent.Marks[1] == logo and parent.Marks[2] == fill)
            assert(parent.Inherited:GetWidth() == 21 and parent.Inherited:GetHeight() == 13)
            for _, key in ipairs({'Inherited', 'InheritedTexture', 'InheritedMask'}) do
                assert(parent[key]:GetNumPoints() == 1, key .. ' has an own anchor')
                assert(parent[key]:GetPoint() == 'CENTER', key)
            end
            assert(parent.Filled:GetNumPoints() == 2, 'no anchor at all: default corners')
            assert(parent.Anchored:GetNumPoints() == 1, 'the template has the anchor')
            assert(parent.Anchored:GetPoint() == 'LEFT')
        end
    "#;

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
#[test]
fn vector_graphics_xml_creates_layered_regions() {
    let env = WowLuaEnv::new().expect("Lua environment");
    let fixture = write_fixture(
        "VectorRegionProbe",
        "## Title: VectorRegionProbe\nprobe.xml\n",
        &[("probe.xml", VECTOR_GRAPHICS_XML)],
    );
    load_fixture(&env, &fixture);
    env.exec(VECTOR_GRAPHICS_ASSERTIONS)
        .expect("check layered VectorGraphics objects");
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
const VECTOR_TEMPLATE_XML: &str = r#"<Ui>
  <Script>
    VectorLog = {}
    VectorTemplateMixin = { Answer = function() return "mixed" end }
  </Script>
  <Texture name="VectorChainBase" virtual="true" parentKey="Base" parentArray="Marks"
      mixin="VectorTemplateMixin" scale="0.5" alpha="0.25" hidden="true">
    <Size x="30" y="20"/>
    <Anchors><Anchor point="LEFT" x="4"/></Anchors>
    <KeyValues><KeyValue key="fromBase" value="kept"/></KeyValues>
    <Animations><AnimationGroup parentKey="Pulse"><Alpha fromAlpha="0" toAlpha="1" duration="1"/></AnimationGroup></Animations>
    <Scripts>
      <OnLoad>table.insert(VectorLog, "load")</OnLoad>
      <OnShow>table.insert(VectorLog, "show")</OnShow>
    </Scripts>
  </Texture>
  <Texture name="VectorChainMiddle" virtual="true" inherits="VectorChainBase" parentKey="Middle"
      parentArray="Marks"/>
  <Frame name="VectorChainOwner" parent="UIParent">
    <Layers><Layer level="ARTWORK">
      <VectorGraphics parentKey="Own" parentArray="Marks" inherits="VectorChainMiddle"/>
    </Layer></Layers>
  </Frame>
</Ui>"#;

const VECTOR_ELEMENT_XML: &str = r#"<Ui>
  <Script>
    VectorElementLog = {}
    VectorElementMixin = { Answer = function() return "mixed" end }
  </Script>
  <VectorGraphics name="VectorElementTemplate" virtual="true" parentKey="Mark" file="Interface/Base.svg">
    <Size x="30" y="20"/>
    <KeyValues><KeyValue key="fromTemplate" value="kept"/></KeyValues>
  </VectorGraphics>
  <Frame name="VectorElementOwner" parent="UIParent">
    <Layers><Layer level="ARTWORK">
      <VectorGraphics parentKey="Plain" inherits="VectorElementTemplate"/>
      <VectorGraphics parentKey="Own" inherits="VectorElementTemplate" file="Interface/Own.svg"
          mixin="VectorElementMixin">
        <KeyValues><KeyValue key="own" value="7" type="number"/></KeyValues>
        <Animations><AnimationGroup parentKey="Pulse"><Alpha fromAlpha="0" toAlpha="1" duration="1"/></AnimationGroup></Animations>
        <Scripts><OnLoad>table.insert(VectorElementLog, self:GetSVGFileID())</OnLoad></Scripts>
      </VectorGraphics>
    </Layer></Layers>
  </Frame>
</Ui>"#;

/// A `<VectorGraphics>` can be a template, and the element loads its own file, mixin, key values,
/// scripts and animations.
#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
#[test]
fn a_vector_graphics_element_loads_its_own_content_and_templates() {
    let env = WowLuaEnv::new().expect("Lua environment");
    let fixture = write_fixture(
        "VectorElementProbe",
        "## Title: VectorElementProbe\nprobe.xml\n",
        &[("probe.xml", VECTOR_ELEMENT_XML)],
    );
    load_fixture(&env, &fixture);
    env.exec(
        r#"
        local owner = VectorElementOwner
        local plain, own = owner.Plain, owner.Own
        assert(plain.fromTemplate == "kept" and own.fromTemplate == "kept")
        assert(plain:GetWidth() == 30 and own:GetHeight() == 20)
        assert(plain:GetSVGFileID() == "Interface/Base.svg", tostring(plain:GetSVGFileID()))
        assert(own:GetSVGFileID() == "Interface/Own.svg")
        assert(own.Answer() == "mixed" and own.own == 7 and plain.own == nil)
        assert(own.Pulse:GetObjectType() == "AnimationGroup")
        assert(table.concat(VectorElementLog, " ") == "Interface/Own.svg", "OnLoad sees the file")
        local made = CreateFrame("Frame", nil, UIParent):CreateVectorGraphics(nil, "ARTWORK", "VectorElementTemplate")
        assert(made:HasSVG() and made.fromTemplate == "kept")
        "#,
    )
    .expect("check VectorGraphics element content");
    let sim = env.state().borrow();
    let warned = sim
        .pending_warnings
        .iter()
        .any(|text| text.contains("VectorGraphics"));
    assert!(!warned, "{:?}", sim.pending_warnings);
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
#[test]
fn vector_graphics_gets_the_region_content_of_every_template_level() {
    let env = WowLuaEnv::new().expect("Lua environment");
    let fixture = write_fixture(
        "VectorTemplateProbe",
        "## Title: VectorTemplateProbe\nprobe.xml\n",
        &[("probe.xml", VECTOR_TEMPLATE_XML)],
    );
    load_fixture(&env, &fixture);
    env.exec(
        r#"
        local function check(owner, region, marks)
            assert(owner.Base == region and owner.Middle == region, 'parentKey of each level')
            assert(#owner.Marks == marks, 'parentArray of each level: ' .. #owner.Marks)
            assert(region:GetObjectType() == 'VectorGraphics')
            assert(region.Answer() == 'mixed' and region.fromBase == 'kept')
            assert(region:GetScale() == 1 and region:GetWidth() == 30 and region:GetHeight() == 20)
            local point, target, _, x = region:GetPoint(1)
            assert(region:GetNumPoints() == 1 and point == 'LEFT' and target == owner and x == 4)
            assert(region.Pulse:GetObjectType() == 'AnimationGroup')
            assert(region:GetAlpha() == 1 and region:IsShown(), 'alpha and hidden do not apply')
            assert(table.concat(VectorLog, ' ') == 'load show', table.concat(VectorLog, ' '))
        end
        check(VectorChainOwner, VectorChainOwner.Own, 3)
        VectorLog = {}
        local host = CreateFrame('Frame', nil, UIParent)
        check(host, host:CreateVectorGraphics(nil, 'ARTWORK', 'VectorChainMiddle'), 2)
        local names = 'VectorChainBase, VectorChainMiddle'
        local ok, reason = pcall(host.CreateVectorGraphics, host, nil, 'ARTWORK', names)
        assert(not ok and reason:find([[Couldn't find inherited node "]] .. names .. '"', 1, true), reason)
        assert(host:GetNumRegions() == 1 and #host.Marks == 2, 'a bad name makes no region')
        "#,
    )
    .expect("check VectorGraphics template content");
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
const VECTOR_REGION_PROPERTIES: &str = r#"<Ui>
  <Frame name="VectorPropertyOwner" parent="UIParent">
    <Layers>
      <Layer level="ARTWORK" textureSubLevel="3">
        <VectorGraphics parentKey="Plain" alpha="0.25" hidden="true"/>
        <VectorGraphics parentKey="Colored"><Color r="0.2" g="0.4" b="0.6" a="0.5"/></VectorGraphics>
      </Layer>
      <Layer level="OVERLAY" textureSubLevel="12"><VectorGraphics parentKey="High"/></Layer>
      <Layer level="BACKGROUND" textureSubLevel="-12"><VectorGraphics parentKey="Low"/></Layer>
    </Layers>
  </Frame>
</Ui>"#;

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
fn check_vector_region_properties(assertions: &str) {
    let env = WowLuaEnv::new().expect("Lua environment");
    let fixture = write_fixture(
        "VectorPropertyProbe",
        "## Title: VectorPropertyProbe\nprobe.xml\n",
        &[("probe.xml", VECTOR_REGION_PROPERTIES)],
    );
    load_fixture(&env, &fixture);
    env.exec(assertions)
        .expect("check VectorGraphics properties");
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
#[test]
fn vector_graphics_xml_ignores_alpha_attribute() {
    check_vector_region_properties(
        "assert(VectorPropertyOwner.Plain:GetAlpha() == 1, 'XML alpha attribute applied')",
    );
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
#[test]
fn vector_graphics_xml_ignores_hidden_attribute() {
    check_vector_region_properties(
        "assert(VectorPropertyOwner.Plain:IsShown(), 'XML hidden attribute applied')",
    );
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
#[test]
fn vector_graphics_xml_uses_profile_child_color() {
    let (r, g, b, a) = if cfg!(feature = "client-wowforever") {
        (0.2, 0.4, 0.6, 0.5)
    } else {
        (1.0, 1.0, 1.0, 1.0)
    };
    check_vector_region_properties(&format!(
        r#"
        local r, g, b, a = VectorPropertyOwner.Colored:GetVertexColor()
        local function near(actual, expected) return math.abs(actual - expected) < 1 / 255 end
        assert(near(r, {r}) and near(g, {g}) and near(b, {b}) and near(a, {a}),
                'unexpected XML child Color: ' .. table.concat({{r, g, b, a}}, ', '))
    "#
    ));
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
#[test]
fn vector_graphics_xml_uses_layer_sub_level() {
    check_vector_region_properties(
        r#"
        local owner = VectorPropertyOwner
        local function check(region, expected)
            local _, sub = region:GetDrawLayer()
            assert(sub == expected, 'draw sub-level: expected ' .. expected .. ', got ' .. tostring(sub))
        end
        check(owner.Plain, 3)
        check(owner.High, 7)
        check(owner.Low, -8)
    "#,
    );
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
#[test]
fn vector_graphics_xml_defaults_to_parent_corners() {
    check_vector_region_properties(
        r#"
        local owner = VectorPropertyOwner
        local vg = owner.Plain
        assert(vg:GetNumPoints() == 2, 'missing default corner points')
        local points = {}
        for index = 1, 2 do
            local point, target, relativePoint, x, y = vg:GetPoint(index)
            assert(target == owner and relativePoint == point and x == 0 and y == 0)
            points[point] = true
        end
        assert(points.TOPLEFT and points.BOTTOMRIGHT)
    "#,
    );
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
const VECTOR_MISSING_TEMPLATE: &str = r#"<Ui>
  <Frame name="VectorTypoOwner">
    <Layers><Layer>
      <VectorGraphics parentKey="Before"/>
      <VectorGraphics parentKey="Typo" inherits="NoSuchTemplate"/>
      <Texture parentKey="Sibling" inherits="NoSuchTextureTemplate"/>
    </Layer></Layers>
    <Frames><Frame parentKey="Child"/></Frames>
    <Animations><AnimationGroup parentKey="Group"/></Animations>
  </Frame>
</Ui>"#;

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
#[test]
fn vector_graphics_xml_missing_template_uses_previous_cursor() {
    let duplicate_size = VECTOR_MISSING_TEMPLATE.replace(
        "<Layers>",
        "<Size x=\"5\" y=\"7\"/><Size x=\"8\" y=\"9\"/><Layers>",
    );
    for xml in [VECTOR_MISSING_TEMPLATE, &duplicate_size] {
        assert_eq!(
            load_source_location_warnings("VectorTypoProbe", &[("probe.xml", xml)]),
            vec![
                "Interface/AddOns/VectorTypoProbe/probe.xml:4 Couldn't find inherited node: NoSuchTemplate",
                "Interface/AddOns/VectorTypoProbe/probe.xml:5 Couldn't find inherited node: NoSuchTextureTemplate",
            ]
        );
    }
}

/// Clean-room answers 477 (Q2) and 484: `inherits` of a texture or a VectorGraphics is one name,
/// also with a comma.
#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
#[test]
fn texture_inherits_with_a_comma_is_one_missing_name() {
    let xml = r#"<Ui>
  <Texture name="CommaTextureA" virtual="true"/>
  <Texture name="CommaTextureB" virtual="true"/>
  <Frame name="CommaTextureOwner">
    <Layers><Layer>
      <Texture parentKey="List" inherits="CommaTextureA, CommaTextureB"/>
      <VectorGraphics parentKey="Vector" inherits="CommaTextureA, CommaTextureB"/>
    </Layer></Layers>
  </Frame>
</Ui>"#;
    let warnings = load_source_location_warnings("CommaTextureProbe", &[("probe.xml", xml)]);
    assert_eq!(warnings.len(), 2, "{warnings:?}");
    for warning in &warnings {
        assert!(
            warning.ends_with("Couldn't find inherited node: CommaTextureA, CommaTextureB"),
            "{warnings:?}"
        );
    }
}

/// Clean-room answer 477, Q2: the templates of a region load their own templates the same way.
#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
#[test]
fn region_reports_a_template_that_is_missing_at_the_second_level() {
    let xml = r#"<Ui>
  <Texture name="DeepMissTexture" virtual="true" inherits="NoSuchTextureBase"/>
  <FontString name="DeepMissText" virtual="true" inherits="NoSuchTextBase"/>
  <Frame name="DeepMissOwner">
    <Layers><Layer>
      <Texture parentKey="Texture" inherits="DeepMissTexture"/>
      <FontString parentKey="Text" inherits="GameFontNormal, DeepMissText"/>
      <FontString parentKey="Plain" inherits="GameFontNormal"/>
    </Layer></Layers>
  </Frame>
</Ui>"#;
    let warnings = load_source_location_warnings("DeepMissProbe", &[("probe.xml", xml)]);
    assert_eq!(warnings.len(), 2, "{warnings:?}");
    for (warning, name) in warnings.iter().zip(["NoSuchTextureBase", "NoSuchTextBase"]) {
        let expected = format!("Couldn't find inherited node: {name}");
        assert!(warning.ends_with(&expected), "{warnings:?}");
    }
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
#[test]
fn vector_graphics_xml_missing_template_keeps_loading_frame() {
    let env = WowLuaEnv::new().expect("Lua environment");
    install_collector(&env);
    let fixture = write_fixture(
        "VectorTypoProbe",
        "## Title: VectorTypoProbe\nprobe.xml\n",
        &[("probe.xml", VECTOR_MISSING_TEMPLATE)],
    );
    load_fixture(&env, &fixture);
    env.exec(
        r#"
        local owner = VectorTypoOwner
        assert(owner.Sibling, 'a template miss dropped the next layered region')
        assert(owner.Typo:GetObjectType() == 'VectorGraphics')
        assert(owner.Child and owner.Group, 'a template miss stopped frame finalization')
        assert(not pcall(owner.CreateVectorGraphics, owner, nil, 'ARTWORK', 'NoSuchTemplate'),
                'the direct Lua factory must still reject a typo')
    "#,
    )
    .expect("continue after layered template miss");
    assert_eq!(
        drain_and_capture(&env),
        vec![
            "Couldn't find inherited node: NoSuchTemplate",
            "Couldn't find inherited node: NoSuchTextureTemplate",
        ]
    );
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
#[test]
fn vector_graphics_xml_writes_status_cursor_for_named_and_anonymous_regions() {
    let xml = r#"<Ui>
  <Frame name="VectorCursorOwner">
    <Layers><Layer level="ARTWORK">
      <VectorGraphics name="NamedVectorCursor" />
    </Layer></Layers>
    <Animations><AnimationGroup name="AfterNamed" looping="bad-named" /></Animations>
    <Layers><Layer level="OVERLAY">
      <VectorGraphics />
    </Layer></Layers>
    <Animations><AnimationGroup name="AfterAnonymous" looping="bad-anonymous" /></Animations>
  </Frame>
</Ui>"#;
    assert_eq!(
        load_source_location_warnings("VectorCursorProbe", &[("probe.xml", xml)]),
        vec![
            "Interface/AddOns/VectorCursorProbe/probe.xml:4 AnimationGroup AfterNamed: Invalid looping value: bad-named",
            "Interface/AddOns/VectorCursorProbe/probe.xml:8 AnimationGroup AfterAnonymous: Invalid looping value: bad-anonymous",
        ]
    );
}

const NESTED_INTRINSIC_XML: &str = r#"<Ui>
  <Frame name="RootIntrinsic" intrinsic="true" />
  <RootIntrinsic name="NestedIntrinsic" intrinsic="true">
    <Scripts><OnLoad>end,(function() end)()--</OnLoad></Scripts>
  </RootIntrinsic>
  <Include file="child.xml" />
</Ui>"#;

#[test]
fn xml_diagnostics_warn_unrecognized_intrinsic_and_instantiate_nested_intrinsic() {
    let env = WowLuaEnv::new().expect("Lua environment");
    install_collector(&env);
    let fixture = write_fixture(
        "WarningProbe",
        "## Title: WarningProbe\nprobe.xml\n",
        &[
            ("probe.xml", NESTED_INTRINSIC_XML),
            ("child.xml", "<Ui><NestedIntrinsic /></Ui>"),
        ],
    );
    load_fixture(&env, &fixture);
    assert_eq!(
        drain_and_capture(&env),
        vec![
            "Unrecognized XML: RootIntrinsic",
            "Unrecognized XML attribute: name",
            "Unrecognized XML attribute: intrinsic",
            "Unrecognized XML: Scripts",
            "Unrecognized XML: OnLoad",
            "Unknown frame type: NestedIntrinsic",
        ]
    );
}

/// VERIFIED (clean-room 268): 0 and an empty value give no warning, and the text
/// names other limits than the real ones.
#[test]
fn animation_order_outside_0_and_99_warns() {
    let env = WowLuaEnv::new().expect("Lua environment");
    install_collector(&env);
    let fixture = write_fixture(
        "OrderProbe",
        "## Title: OrderProbe\nprobe.xml\n",
        &[(
            "probe.xml",
            r#"<Ui>
  <Frame name="OrderProbeFrame"><Animations><AnimationGroup>
    <Alpha name="OrderProbeHigh" order="100" />
    <Alpha name="OrderProbeLow" order="-1" />
    <Alpha name="OrderProbeFirst" order="0" />
    <Alpha name="OrderProbeLast" order="99" />
    <Alpha name="OrderProbeEmpty" order="" />
  </AnimationGroup></Animations></Frame>
</Ui>"#,
        )],
    );
    load_fixture(&env, &fixture);
    assert_eq!(
        drain_and_capture(&env),
        vec![
            "OrderProbeHigh: Invalid order value: 100. Order must be between 1 and 100.",
            "OrderProbeLow: Invalid order value: -1. Order must be between 1 and 100.",
        ]
    );
}

#[test]
fn animation_group_invalid_looping_warns_once_and_valid_value_stays_silent() {
    let env = WowLuaEnv::new().expect("Lua environment");
    install_collector(&env);
    let fixture = write_fixture(
        "LoopProbe",
        "## Title: LoopProbe\nprobe.xml\n",
        &[(
            "probe.xml",
            r#"<Ui>
  <Frame name="LoopProbeFrame"><Animations>
    <AnimationGroup name="AnimationGroup" looping="nonsense" />
    <AnimationGroup name="ValidGroup" looping="REPEAT" />
  </Animations></Frame>
</Ui>"#,
        )],
    );
    load_fixture(&env, &fixture);
    assert_eq!(
        drain_and_capture(&env),
        vec!["AnimationGroup AnimationGroup: Invalid looping value: nonsense"]
    );
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
const LOOPING_LOCATION_XML: &str = r#"<Ui>
  <Frame name="LoopWarningFirst">
    <Animations>
      <AnimationGroup looping="invalid-first" />
      <AnimationGroup looping="REPEAT" />
    </Animations>
  </Frame>
  <Frame name="LoopWarningSecond">
    <Animations>
      <AnimationGroup name="Spin" looping="invalid-second" />
    </Animations>
  </Frame>
</Ui>"#;

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
#[test]
fn animation_group_looping_warning_uses_frame_line_at_emission() {
    let env = WowLuaEnv::new().expect("Lua environment");
    install_collector(&env);
    env.exec("C_CVar.SetCVar('enableSourceLocationLookup', '1')")
        .expect("enable source location lookup");
    let fixture = write_fixture(
        "LoopLocationProbe",
        "## Title: LoopLocationProbe\nprobe.xml\n",
        &[("probe.xml", LOOPING_LOCATION_XML)],
    );
    load_fixture(&env, &fixture);
    env.exec("C_CVar.SetCVar('enableSourceLocationLookup', '0')")
        .expect("disable source location lookup before delivery");
    assert_eq!(
        drain_and_capture(&env),
        vec![
            "Interface/AddOns/LoopLocationProbe/probe.xml:2 AnimationGroup AnimationGroup: Invalid looping value: invalid-first",
            "Interface/AddOns/LoopLocationProbe/probe.xml:8 AnimationGroup Spin: Invalid looping value: invalid-second",
        ]
    );
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
const LOOPING_REGION_CURSOR_XML: &str = r#"<Ui>
  <Frame name="LoopCursorFrame">
    <Frames>
      <Button name="LoopCursorChild" />
    </Frames>
    <Animations><AnimationGroup name="AfterChild" looping="bad-child" /></Animations>
    <Layers><Layer level="ARTWORK">
      <Texture />
    </Layer></Layers>
    <Animations><AnimationGroup name="AfterTexture" looping="bad-texture" /></Animations>
    <Layers><Layer level="ARTWORK">
      <MaskTexture />
    </Layer></Layers>
    <Animations><AnimationGroup name="AfterMask" looping="bad-mask" /></Animations>
    <Layers><Layer level="ARTWORK">
      <FontString />
    </Layer></Layers>
    <Animations><AnimationGroup name="AfterFont" looping="bad-font" /></Animations>
    <Layers><Layer level="ARTWORK">
      <Line />
    </Layer></Layers>
    <Animations><AnimationGroup name="AfterLine" looping="bad-line" /></Animations>
  </Frame>
</Ui>"#;

#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
fn load_source_location_warnings(addon: &str, files: &[(&str, &str)]) -> Vec<String> {
    let env = WowLuaEnv::new().expect("Lua environment");
    install_collector(&env);
    env.exec("C_CVar.SetCVar('enableSourceLocationLookup', '1')")
        .expect("enable source location lookup");
    let toc = format!("## Title: {addon}\nprobe.xml\n");
    let fixture = write_fixture(addon, &toc, files);
    load_fixture(&env, &fixture);
    drain_and_capture(&env)
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
#[test]
fn animation_group_looping_warning_keeps_latest_region_line() {
    let warnings = load_source_location_warnings(
        "LoopCursorProbe",
        &[("probe.xml", LOOPING_REGION_CURSOR_XML)],
    );
    assert_eq!(
        warnings,
        vec![
            "Interface/AddOns/LoopCursorProbe/probe.xml:4 AnimationGroup AfterChild: Invalid looping value: bad-child",
            "Interface/AddOns/LoopCursorProbe/probe.xml:8 AnimationGroup AfterTexture: Invalid looping value: bad-texture",
            "Interface/AddOns/LoopCursorProbe/probe.xml:12 AnimationGroup AfterMask: Invalid looping value: bad-mask",
            "Interface/AddOns/LoopCursorProbe/probe.xml:16 AnimationGroup AfterFont: Invalid looping value: bad-font",
            "Interface/AddOns/LoopCursorProbe/probe.xml:20 AnimationGroup AfterLine: Invalid looping value: bad-line",
        ]
    );
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
const LOOPING_ANCHOR_SCRIPT_XML: &str = r#"<Ui>
  <Frame name="LoopAnchorTarget" />
  <Frame name="LoopCursorWriters">
    <Anchors>
      <Anchor point="TOPLEFT" relativeTo="LoopAnchorTarget" />
      <Anchor point="BOTTOMRIGHT" relativeTo="LoopAnchorTarget" />
    </Anchors>
    <Animations><AnimationGroup name="AfterAnchor" looping="bad-anchor" /></Animations>
    <Scripts>
      <OnLoad>LoopCursorLoaded = true</OnLoad>
      <OnClick>LoopCursorClicked = true</OnClick>
      <bogus />
    </Scripts>
    <Animations><AnimationGroup name="AfterUnsupported" looping="bad-unsupported" /></Animations>
    <Scripts>
      <OnEvent>local x = = 1</OnEvent>
    </Scripts>
    <Animations><AnimationGroup name="AfterMalformed" looping="bad-malformed" /></Animations>
  </Frame>
</Ui>"#;

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
#[test]
fn animation_group_looping_warning_follows_anchor_and_script_nodes() {
    let warnings = load_source_location_warnings(
        "LoopCursorWriters",
        &[("probe.xml", LOOPING_ANCHOR_SCRIPT_XML)],
    );
    let looping: Vec<_> = warnings
        .iter()
        .filter(|w| w.contains(": Invalid looping value:"))
        .collect();
    assert_eq!(
        looping,
        vec![
            "Interface/AddOns/LoopCursorWriters/probe.xml:6 AnimationGroup AfterAnchor: Invalid looping value: bad-anchor",
            "Interface/AddOns/LoopCursorWriters/probe.xml:11 AnimationGroup AfterUnsupported: Invalid looping value: bad-unsupported",
            "Interface/AddOns/LoopCursorWriters/probe.xml:16 AnimationGroup AfterMalformed: Invalid looping value: bad-malformed",
        ]
    );
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
const LOOPING_NATIVE_FRAME_XML: &str = r#"<Ui>
  <MapScene name="LoopMapScene">
    <Animations>
      <AnimationGroup name="AfterMapScene" looping="bad-map" />
    </Animations>
  </MapScene>
  <ModelFFX name="LoopModelFFX">
    <Animations>
      <AnimationGroup name="AfterModelFFX" looping="bad-model" />
    </Animations>
  </ModelFFX>
</Ui>"#;

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
#[test]
fn animation_group_looping_warning_tracks_mapscene_and_modelfx() {
    let warnings = load_source_location_warnings(
        "LoopNativeFrames",
        &[("probe.xml", LOOPING_NATIVE_FRAME_XML)],
    );
    assert_eq!(
        warnings,
        vec![
            "Interface/AddOns/LoopNativeFrames/probe.xml:2 AnimationGroup AfterMapScene: Invalid looping value: bad-map",
            "Interface/AddOns/LoopNativeFrames/probe.xml:7 AnimationGroup AfterModelFFX: Invalid looping value: bad-model",
        ]
    );
}

const TOP_LEVEL_ANIMATION_GROUP_XML: &str = r#"<Ui>
  <AnimationGroup name="TopLevelBad" looping="bad-top" />
  <Include file="child.xml" />
  <AnimationGroup name="AfterInclude" looping="bad-after-include" />
  <Script file="child.lua" />
  <AnimationGroup name="AfterScript" looping="bad-after-script" />
  <Frame name="TopLevelNestedFrame">
    <Scripts>
      <OnLoad>TopLevelNestedLoaded = true</OnLoad>
    </Scripts>
    <Animations>
      <AnimationGroup name="TopLevelNested" looping="bad-nested" />
    </Animations>
  </Frame>
</Ui>"#;

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
#[test]
fn top_level_animation_group_does_not_warn_for_invalid_looping() {
    let warnings = load_source_location_warnings(
        "LoopTopLevel",
        &[
            ("probe.xml", TOP_LEVEL_ANIMATION_GROUP_XML),
            ("child.xml", "<Ui><Frame name=\"LoopIncludedFrame\" /></Ui>"),
            ("child.lua", "LoopScriptRan = true\n"),
        ],
    );
    assert_eq!(
        warnings,
        vec![
            "Interface/AddOns/LoopTopLevel/probe.xml:9 AnimationGroup TopLevelNested: Invalid looping value: bad-nested",
        ]
    );
}

const ACTOR_UNKNOWN_SCRIPT_XML: &str = r#"<Ui>
  <Actor name="ActorProbeTemplate" virtual="true">
    <Scripts>
      <OnEvent>ActorProbeEventRan = true</OnEvent>
      <OnLoad>ActorProbeLoaded = true</OnLoad>
      <OnClick>ActorProbeClickRan = true</OnClick>
    </Scripts>
  </Actor>
</Ui>"#;

const ACTOR_UNKNOWN_SCRIPT_LUA: &str = r#"
            local scene = CreateFrame("ModelScene")
            scene:CreateActor(nil, "ActorProbeTemplate")
            return ActorProbeLoaded == true and ActorProbeEventRan ~= true and ActorProbeClickRan ~= true
            "#;

#[test]
fn actor_template_warns_unknown_script_elements_by_name_in_xml_order() {
    let env = WowLuaEnv::new().expect("Lua environment");
    install_collector(&env);
    let fixture = write_fixture(
        "ActorProbe",
        "## Title: ActorProbe\nprobe.xml\n",
        &[("probe.xml", ACTOR_UNKNOWN_SCRIPT_XML)],
    );
    load_fixture(&env, &fixture);
    let loaded: bool = env.eval(ACTOR_UNKNOWN_SCRIPT_LUA).expect("create actor");
    assert!(
        loaded,
        "valid actor OnLoad must run and invalid scripts must not bind"
    );
    assert_eq!(
        drain_and_capture(&env),
        vec![
            "ModelSceneActor: Unknown script element OnEvent",
            "ModelSceneActor: Unknown script element OnClick",
        ]
    );
}

const ANCHOR_WARNINGS_XML: &str = r#"<Ui>
  <Frame name="AnchorTarget" />
  <Frame name="SelfAnchor">
    <Anchors><Anchor relativeTo="SelfAnchor" /></Anchors>
  </Frame>
  <Frame>
    <Anchors><Anchor relativeTo="AnchorTarget" /></Anchors>
  </Frame>
  <Frame name="MissingAnchor">
    <Anchors><Anchor relativeTo="MissingFrame" /></Anchors>
  </Frame>
</Ui>"#;

#[test]
fn anchors_warn_for_self_and_missing_targets_but_not_valid_targets() {
    let env = WowLuaEnv::new().expect("Lua environment");
    install_collector(&env);
    let fixture = write_fixture(
        "AnchorProbe",
        "## Title: AnchorProbe\nprobe.xml\n",
        &[("probe.xml", ANCHOR_WARNINGS_XML)],
    );
    load_fixture(&env, &fixture);
    let self_points: i32 = env
        .eval("return SelfAnchor:GetNumPoints()")
        .expect("self anchor points");
    assert_eq!(self_points, 0);
    assert_eq!(
        drain_and_capture(&env),
        vec![
            "SelfAnchor: anchored to itself: SelfAnchor",
            "MissingAnchor: Couldn't find relative frame: MissingFrame",
        ]
    );
}

#[cfg(any(
    feature = "client-retail",
    feature = "client-wowforever",
    feature = "client-ptr"
))]
#[test]
fn duplicate_toc_file_load_is_reported_with_first_line() {
    let env = WowLuaEnv::new().expect("Lua environment");
    install_collector(&env);
    let fixture = write_fixture(
        "RepeatProbe",
        "## Title: RepeatProbe\nA.lua\n./A.lua\n",
        &[("A.lua", "RepeatProbeRuns = (RepeatProbeRuns or 0) + 1\n")],
    );
    load_fixture(&env, &fixture);
    let runs: i32 = env
        .eval("return RepeatProbeRuns")
        .expect("duplicate file still loads both times");
    assert_eq!(runs, 2);
    let expected = if cfg!(feature = "client-wowforever") {
        Vec::new()
    } else {
        vec![
            "Duplicate File Load Detected. [Interface/AddOns/RepeatProbe/A.lua] first loaded at [UnknownFile:2]",
        ]
    };
    assert_eq!(drain_and_capture(&env), expected);
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
#[test]
fn error_handler_failure_queues_warning_only_when_handler_errors() {
    let env = WowLuaEnv::new().expect("Lua environment");
    install_collector(&env);
    env.exec(
        r#"
        local previous = geterrorhandler()
        seterrorhandler(function()
            error("handler error", 0)
        end)
        securecallfunction(error, "callback failure", 0)
        seterrorhandler(previous)
        securecallfunction(error, "normal failure", 0)
        "#,
    )
    .expect("securecall errors");
    assert_eq!(drain_and_capture(&env), vec!["handler error"]);
}

const UNKNOWN_ACTOR_SCRIPTS: [&str; 64] = [
    "OnAnimStarted",
    "OnArrowPressed",
    "OnAttributeChanged",
    "OnButtonUpdate",
    "OnChar",
    "OnCharComposition",
    "OnClick",
    "OnColorSelect",
    "OnCooldownDone",
    "OnCursorChanged",
    "OnDisable",
    "OnDoubleClick",
    "OnDragStart",
    "OnDragStop",
    "OnDressModel",
    "OnEditFocusGained",
    "OnEditFocusLost",
    "OnEnable",
    "OnEnter",
    "OnEnterPressed",
    "OnError",
    "OnEscapePressed",
    "OnEvent",
    "OnExternalLink",
    "OnFinished",
    "OnGamePadButtonDown",
    "OnGamePadButtonUp",
    "OnGamePadStick",
    "OnHide",
    "OnHorizontalScroll",
    "OnHyperlinkClick",
    "OnHyperlinkEnter",
    "OnHyperlinkLeave",
    "OnInputLanguageChanged",
    "OnKeyDown",
    "OnKeyUp",
    "OnLeave",
    "OnLoop",
    "OnMinMaxChanged",
    "OnMouseDown",
    "OnMouseUp",
    "OnMouseWheel",
    "OnMovieFinished",
    "OnPanFinished",
    "OnPause",
    "OnPlay",
    "OnReceiveDrag",
    "OnRequestNewSize",
    "OnScrollRangeChanged",
    "OnShow",
    "OnSizeChanged",
    "OnSpacePressed",
    "OnStop",
    "OnTabPressed",
    "OnTextChanged",
    "OnTextSet",
    "OnTooltipCleared",
    "OnTooltipSetDefaultAnchor",
    "OnTooltipSetFramestack",
    "OnUiMapChanged",
    "OnValueChanged",
    "OnVerticalScroll",
    "PostClick",
    "PreClick",
];

fn expected_actor_warning_prefix() -> Vec<String> {
    let mut expected = Vec::new();
    while expected.len() < 100 {
        for name in UNKNOWN_ACTOR_SCRIPTS {
            if expected.len() == 100 {
                break;
            }
            expected.push(format!("ModelSceneActor: Unknown script element {name}"));
        }
    }
    expected
}

const WARNING_DRAIN_LUA: &str = r#"
        local scene = CreateFrame("ModelScene")
        scene:CreateActor(nil, "CapTemplate")
        scene:CreateActor(nil, "CapTemplate")
        "#;

#[test]
fn warning_drain_caps_at_one_hundred_and_discards_the_excess() {
    let env = WowLuaEnv::new().expect("Lua environment");
    install_collector(&env);
    let mut scripts = String::new();
    for name in UNKNOWN_ACTOR_SCRIPTS {
        scripts.push_str(&format!("<{name}>local x = 1</{name}>"));
    }
    let xml = format!(
        "<Ui><Actor name=\"CapTemplate\" virtual=\"true\"><Scripts>{scripts}</Scripts></Actor></Ui>"
    );
    let fixture = write_fixture(
        "CapProbe",
        "## Title: CapProbe\nprobe.xml\n",
        &[("probe.xml", &xml)],
    );
    load_fixture(&env, &fixture);
    env.exec(WARNING_DRAIN_LUA)
        .expect("create actors for warning cap");
    let first = drain_and_capture(&env);
    assert_eq!(first, expected_actor_warning_prefix());
    let second = drain_and_capture(&env);
    assert_eq!(
        second, first,
        "excess warnings are discarded, not carried over"
    );
}

const OUTER_WARNINGS_XML: &str = r#"<Ui>
  <Frame name="OperationAnchor" virtual="true">
    <Anchors><Anchor relativeTo="MissingInner" /></Anchors>
  </Frame>
  <Frame name="OperationOuter" virtual="true">
    <Anchors><Anchor relativeTo="MissingOuter" /></Anchors>
    <Scripts>
      <OnLoad>CreateFrame("Frame", "OperationChild", nil, "OperationAnchor")</OnLoad>
    </Scripts>
  </Frame>
  <Frame name="OperationTop" inherits="OperationOuter" />
</Ui>"#;

#[test]
fn xml_frame_creation_keeps_outer_operation_warnings_until_load_finishes() {
    let env = WowLuaEnv::new().expect("Lua environment");
    install_collector(&env);
    let fixture = write_fixture(
        "OperationProbe",
        "## Title: OperationProbe\nprobe.xml\n",
        &[("probe.xml", OUTER_WARNINGS_XML)],
    );
    env.state().borrow_mut().begin_warning_operation();
    let _ = load_fixture(&env, &fixture);
    env.state().borrow_mut().finish_warning_operation();
    assert_eq!(
        drain_and_capture(&env),
        vec![
            "OperationChild: Couldn't find relative frame: MissingInner",
            "OperationTop: Couldn't find relative frame: MissingOuter",
        ]
    );
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
#[test]
fn inline_xml_script_compile_warning_strips_leading_whitespace_and_lua_error_prefix() {
    let env = WowLuaEnv::new().expect("Lua environment");
    install_collector(&env);
    let fixture = write_fixture(
        "InlineProbe",
        "## Title: InlineProbe\nprobe.xml\n",
        &[(
            "probe.xml",
            r#"<Ui>
  <Frame name="InlineBroken">
    <Scripts>
      <OnLoad>
        local value = 1
        return 'syntax' +
      </OnLoad>
    </Scripts>
  </Frame>
</Ui>"#,
        )],
    );
    let _ = load_fixture(&env, &fixture);
    assert_eq!(
        drain_and_capture(&env),
        vec!["[string \"*UnknownFile:4_OnLoad\"]:3: unexpected symbol near 'end'"]
    );
}

#[test]
fn toc_compile_warning_is_not_prefixed_with_lua_error() {
    let env = WowLuaEnv::new().expect("Lua environment");
    install_collector(&env);
    let fixture = write_fixture(
        "SyntaxProbe",
        "## Title: SyntaxProbe\nbad.lua\n",
        &[("bad.lua", "local x = = 'bad'\n")],
    );
    let _ = load_fixture(&env, &fixture);
    assert_eq!(
        drain_and_capture(&env),
        vec!["Interface/AddOns/SyntaxProbe/bad.lua:1: unexpected symbol near '='"]
    );
}

const INVALID_REGION_LUA: &str = r#"local ok, err = pcall(CreateFrame, "FontString")
assert(not ok, "CreateFrame must reject a FontString type")
assert(
    err == "CreateFrame(): Unknown frame type 'FontString'\nLua Taint: TaintProbe",
    tostring(err)
)
TaintProbeOk = true
"#;

#[test]
fn create_frame_invalid_warner_reports_warning_and_tainted_error_text() {
    let env = WowLuaEnv::new().expect("Lua environment");
    install_collector(&env);
    let fixture = write_fixture(
        "TaintProbe",
        "## Title: TaintProbe\nprobe.lua\n",
        &[("probe.lua", INVALID_REGION_LUA)],
    );
    let _ = load_fixture(&env, &fixture);
    let passed: bool = env
        .eval("return TaintProbeOk == true")
        .expect("TaintProbe result");
    assert!(
        passed,
        "CreateFrame error text must match the tainted client error"
    );
    assert_eq!(
        drain_and_capture(&env),
        vec!["Unknown frame type: FontString"]
    );
}

#[test]
fn font_inheritance_keeps_identity_and_rejects_cycles() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        local base = CreateFont('WarningLaneBaseFont')
        local child = CreateFont(173204)
        assert(base:GetFontObject() == nil)
        base:SetFontHeight(17)
        WarningLaneBaseFont = nil
        assert(CreateFont('WarningLaneBaseFont') == base and base:GetFontHeight() == 17)
        assert(CreateFont('173204') == child)
        child:SetFontObject(base)
        local ok, err = pcall(base.SetFontObject, base, child)
        assert(not ok and err == "WarningLaneBaseFont:SetFontObject(): Can't create a font object loop")
        assert(base:GetFontObject() == nil and child:GetFontObject() == base)
        ok, err = pcall(child.SetFontObject, child, child)
        assert(not ok and err == "173204:SetFontObject(): Can't create a font object loop")
        assert(child:GetFontObject() == base)
        "#,
    )
    .unwrap();
}

#[test]
fn message_frame_font_has_style_and_script_object_state() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        assert(not pcall(CreateFrame, 'Font'))
        local font = CreateFrame('MessageFrame'):GetFontObject()
        local another = CreateFrame('MessageFrame'):GetFontObject()
        assert(font:GetObjectTable() == font and font ~= another)
        assert(font:GetAlpha() == 1 and not font:IsForbidden())
        font:SetAlpha(0.5)
        assert(font:GetAlpha() == 0.5 and another:GetAlpha() == 1)
        font:SetFontHeight(24)
        font:SetToDefaults()
        assert(font:GetAlpha() == 1 and font:GetFontHeight() == 0)
        local restriction = Enum.ScriptObjectAccessRestriction.DenyTaintedAccessWhenAurasAreSecret
        font:AddAccessRestrictions(restriction)
        assert(font:GetAccessRestrictions() == restriction and font:HasAccessConstraints())
        assert(font:HasAnyAccessRestrictions(restriction) and not another:HasAccessConstraints())
        local aspect = Enum.ForbiddenAspect.UntrustedLayoutScriptExecution
        font:AddForbiddenAspects(aspect)
        assert(font:HasAnyForbiddenAspects(aspect))
        assert(font:GetInheritableForbiddenAspects(Enum.ScriptObjectPropagationPath.Layout) == aspect)
        "#,
    )
    .unwrap();
}

fn install_error_recorder(env: &WowLuaEnv) {
    env.exec(
        r#"
        RecordedHandlerErrors = {}
        seterrorhandler(function(message)
            RecordedHandlerErrors[#RecordedHandlerErrors + 1] = tostring(message)
        end)
        "#,
    )
    .expect("install error recorder");
}

fn recorded_error_count(env: &WowLuaEnv) -> i32 {
    env.eval("return #RecordedHandlerErrors")
        .expect("recorded error count")
}

const INLINE_COMPILE_XML: &str = r#"<Ui>
  <Script>
    InlineCompileBrokenRan = true
    return 'syntax' +
  </Script>
  <Script file="bad.lua" />
  <Script>InlineCompileContinued = true</Script>
</Ui>"#;

#[test]
fn inline_xml_compile_failure_reaches_handler_without_warning() {
    let env = WowLuaEnv::new().expect("Lua environment");
    install_collector(&env);
    install_error_recorder(&env);
    let fixture = write_fixture(
        "InlineCompile",
        "## Title: InlineCompile\nx.xml\n",
        &[
            ("x.xml", INLINE_COMPILE_XML),
            ("bad.lua", "local x = = 'bad'\n"),
        ],
    );
    load_fixture(&env, &fixture);
    assert_eq!(recorded_error_count(&env), 2);
    let inline_error: String = env.eval("return RecordedHandlerErrors[1]").unwrap();
    assert_eq!(
        inline_error,
        "[string \"Interface/AddOns/InlineCompile/x.xml:<Scripts>\"]:3: unexpected symbol near '<eof>'"
    );
    let continued: bool = env
        .eval("return InlineCompileContinued == true and InlineCompileBrokenRan == nil")
        .unwrap();
    assert!(continued);
    assert_eq!(
        drain_and_capture(&env),
        ["Interface/AddOns/InlineCompile/bad.lua:1: unexpected symbol near '='"]
    );
}

const ACTOR_SIX_XML: &str = r#"<Ui>
  <Actor name="ActorSix" virtual="true">
    <Scripts>
      <OnUpdate>ActorSixBound.OnUpdate = true</OnUpdate>
      <OnLoad>ActorSixBound.OnLoad = true</OnLoad>
      <OnModelLoading>ActorSixBound.OnModelLoading = true</OnModelLoading>
      <OnModelLoaded>ActorSixBound.OnModelLoaded = true</OnModelLoaded>
      <OnModelCleared>ActorSixBound.OnModelCleared = true</OnModelCleared>
      <OnAnimFinished>ActorSixBound.OnAnimFinished = true</OnAnimFinished>
    </Scripts>
  </Actor>
</Ui>"#;

/// The scripts of an actor (clean-room answer 249).
const ACTOR_SCRIPTS: [&str; 6] = [
    "OnLoad",
    "OnUpdate",
    "OnModelLoading",
    "OnModelLoaded",
    "OnModelCleared",
    "OnAnimFinished",
];

fn fire_actor_script(env: &WowLuaEnv, actor: &str, script: &str) {
    let id = env.state().borrow().widgets.get_id_by_name(actor);
    env.fire_script_handler(id.expect("actor"), script, Vec::new())
        .expect("actor script");
}

#[test]
fn actor_template_binds_all_six_valid_scripts() {
    let env = WowLuaEnv::new().expect("Lua environment");
    install_collector(&env);
    let fixture = write_fixture(
        "ActorSixProbe",
        "## Title: ActorSixProbe\nprobe.xml\n",
        &[("probe.xml", ACTOR_SIX_XML)],
    );
    load_fixture(&env, &fixture);
    let on_load: bool = env
        .eval(
            r#"
        ActorSixBound = {}
        CreateFrame("ModelScene"):CreateActor("ActorSixObject", "ActorSix")
        return ActorSixBound.OnLoad == true
    "#,
        )
        .expect("actor six scripts");
    assert!(on_load, "actor OnLoad body must run");
    env.exec("wipe(ActorSixBound)").expect("reset");
    for name in ACTOR_SCRIPTS {
        fire_actor_script(&env, "ActorSixObject", name);
        let ran: bool = env
            .eval(&format!("return ActorSixBound.{name} == true"))
            .expect("actor script result");
        assert!(ran, "{name} must bind");
    }
    assert_eq!(drain_and_capture(&env), Vec::<String>::new());
}

#[test]
fn actor_template_mixin_is_on_the_actor_before_its_scripts() {
    let env = WowLuaEnv::new().expect("Lua environment");
    install_collector(&env);
    let fixture = write_fixture(
        "ActorMixinProbe",
        "## Title: ActorMixinProbe\nprobe.lua\nprobe.xml\n",
        &[
            (
                "probe.lua",
                "ActorProbeMixin = { OnLoad = function(self) self.loaded = true end, OnReleased = function() return 'released' end }\n",
            ),
            (
                "probe.xml",
                r#"<Ui>
                  <Actor name="ActorWithMixin" mixin="ActorProbeMixin" virtual="true"><Scripts><OnLoad method="OnLoad"/></Scripts></Actor>
                  <Actor name="ActorMixinOnly" mixin="ActorProbeMixin" virtual="true"/>
                </Ui>"#,
            ),
        ],
    );
    load_fixture(&env, &fixture);
    let result: String = env
        .eval(
            r#"
        local scene = CreateFrame("ModelScene")
        local actor = scene:CreateActor(nil, "ActorWithMixin")
        local only = scene:CreateActor(nil, "ActorMixinOnly")
        local plain = scene:CreateActor()
        return table.concat({ tostring(actor.loaded), actor:OnReleased(), only:OnReleased(),
            tostring(plain.OnReleased), tostring(plain.ApplyFromModelSceneActorInfo),
            tostring(actor.SetScript), tostring(actor.GetScript), tostring(actor.HasScript),
            tostring(actor.HookScript) }, " ")
    "#,
        )
        .expect("actor mixin");
    assert_eq!(result, "true released released nil nil nil nil nil nil");
    assert_eq!(drain_and_capture(&env), Vec::<String>::new());
}

#[test]
fn actor_template_slow_script_install_accepts_actor_handlers() {
    let env = WowLuaEnv::new().expect("Lua environment");
    install_collector(&env);
    let fixture = write_fixture(
        "ActorSlowProbe",
        "## Title: ActorSlowProbe\nprobe.xml\n",
        &[(
            "probe.xml",
            r#"<Ui><Actor name="ActorSlow" virtual="true"><Scripts><OnAnimFinished>repeat until true</OnAnimFinished><OnModelLoading function="ActorSlowFunction"/><OnModelLoaded>repeat ActorSlowRan = "body" until true</OnModelLoaded></Scripts></Actor></Ui>"#,
        )],
    );
    load_fixture(&env, &fixture);
    env.exec(
        r#"
        ActorSlowFunction = function(self) ActorSlowRan = self:GetName() end
        CreateFrame("ModelScene"):CreateActor("ActorSlowObject", "ActorSlow")
    "#,
    )
    .expect("actor slow script install");
    for (script, expected) in [
        ("OnModelLoading", "ActorSlowObject"),
        ("OnModelLoaded", "body"),
    ] {
        fire_actor_script(&env, "ActorSlowObject", script);
        let ran: String = env
            .eval("return ActorSlowRan")
            .expect("actor script result");
        assert_eq!(ran, expected, "{script}");
    }
    assert_eq!(drain_and_capture(&env), Vec::<String>::new());
}

const ACTOR_TAINT_XML: &str = r#"<Ui>
  <Actor name="TaintActorTemplate" virtual="true">
    <Scripts>
      <OnLoad>ActorTemplateTaint = debug.getstacktaint()</OnLoad>
    </Scripts>
  </Actor>
</Ui>"#;

#[test]
fn actor_template_preserves_declaration_taint_across_addons() {
    let env = WowLuaEnv::new().expect("Lua environment");
    // The client has no `debug`; the XML of this test reads it.
    env.exec("_G.debug = debug").expect("debug for the XML");
    let owner = write_fixture(
        "ActorOwner",
        "## Title: ActorOwner\nprobe.xml\n",
        &[("probe.xml", ACTOR_TAINT_XML)],
    );
    let user = write_fixture(
        "ActorUser",
        "## Title: ActorUser\nrun.lua\n",
        &[(
            "run.lua",
            "CreateFrame('ModelScene'):CreateActor(nil, 'TaintActorTemplate')\n",
        )],
    );
    load_fixture(&env, &owner);
    load_fixture(&env, &user);
    let taint: String = env
        .eval("return tostring(ActorTemplateTaint)")
        .expect("actor taint");
    assert_eq!(taint, "ActorOwner");
}

#[test]
fn xml_script_cdata_preserves_lua_string_content() {
    let env = WowLuaEnv::new().expect("Lua environment");
    install_collector(&env);
    let fixture = write_fixture(
        "CDataProbe",
        "## Title: CDataProbe\nprobe.xml\n",
        &[(
            "probe.xml",
            r#"<Ui>
  <Frame name="CDataProbeFrame">
    <Scripts>
      <OnLoad><![CDATA[if 2 > 1 then CDataSeen = '<mark>' end]]></OnLoad>
    </Scripts>
  </Frame>
</Ui>"#,
        )],
    );
    let _ = load_fixture(&env, &fixture);
    let seen: String = env.eval("return CDataSeen").expect("CDataSeen value");
    assert_eq!(seen, "<mark>");
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
#[test]
fn inline_xml_script_chunk_line_counts_original_multiline_comments() {
    let env = WowLuaEnv::new().expect("Lua environment");
    install_collector(&env);
    let fixture = write_fixture(
        "CommentLineProbe",
        "## Title: CommentLineProbe\nprobe.xml\n",
        &[(
            "probe.xml",
            r#"<Ui>
<!--
ignored comment
-->
  <Frame name="CommentLineFrame">
    <Scripts>
      <OnLoad>
        local value = 1
        return 'syntax' +
      </OnLoad>
    </Scripts>
  </Frame>
</Ui>"#,
        )],
    );
    let _ = load_fixture(&env, &fixture);
    assert_eq!(
        drain_and_capture(&env),
        vec!["[string \"*UnknownFile:7_OnLoad\"]:3: unexpected symbol near 'end'"]
    );
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
fn broken_event_xml(frame: &str) -> String {
    format!(
        r#"<Ui>
  <Frame name="{frame}">
    <Scripts>
      <OnEvent>local x = = 1</OnEvent>
    </Scripts>
  </Frame>
</Ui>"#
    )
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
#[test]
fn xml_script_compile_failures_are_reported_per_declaration() {
    let env = WowLuaEnv::new().expect("Lua environment");
    install_collector(&env);
    install_error_recorder(&env);
    let fixture = write_fixture(
        "DeclarationProbe",
        "## Title: DeclarationProbe\nA.xml\nB.xml\n",
        &[
            ("A.xml", &broken_event_xml("BrokenFirst")),
            ("B.xml", &broken_event_xml("BrokenSecond")),
        ],
    );
    let _ = load_fixture(&env, &fixture);
    assert_eq!(recorded_error_count(&env), 2);
    let warnings = drain_and_capture(&env);
    assert_eq!(warnings.len(), 2);
    assert!(
        warnings
            .iter()
            .all(|w| w.contains("*UnknownFile:4_OnEvent"))
    );
    assert!(!warnings.iter().any(|w| w.contains("Attempt to reuse")));
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
const WRAPPER_EXECUTION_XML: &str = r#"<Ui>
  <Frame name="RuntimeErrorTemplate" virtual="true">
    <Scripts>
      <OnLoad>end,(function() error('wrapper execution failed', 0) end)()--</OnLoad>
    </Scripts>
  </Frame>
</Ui>"#;

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
const WRAPPER_EXECUTION_LUA: &str = r#"
        CreateFrame('Frame', 'RuntimeErrorOne', UIParent, 'RuntimeErrorTemplate')
        CreateFrame('Frame', 'RuntimeErrorTwo', UIParent, 'RuntimeErrorTemplate')
    "#;

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
#[test]
fn xml_script_runtime_errors_are_not_cached_as_compile_failures() {
    let env = WowLuaEnv::new().expect("Lua environment");
    install_collector(&env);
    install_error_recorder(&env);
    let fixture = write_fixture(
        "RuntimeErrorProbe",
        "## Title: RuntimeErrorProbe\nprobe.xml\n",
        &[("probe.xml", WRAPPER_EXECUTION_XML)],
    );
    let _ = load_fixture(&env, &fixture);
    env.exec(WRAPPER_EXECUTION_LUA)
        .expect("create runtime error frames");
    assert_eq!(recorded_error_count(&env), 2);
    let warnings = drain_and_capture(&env);
    assert!(
        warnings
            .iter()
            .all(|w| w.contains("wrapper execution failed"))
    );
    assert!(!warnings.iter().any(|w| w.contains("Attempt to reuse")));
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
const BROKEN_TEMPLATE_XML: &str = r#"<Ui>
  <Frame name="ReuseBrokenTemplate" virtual="true">
    <Scripts>
      <OnLoad>
        local x = = 1
      </OnLoad>
    </Scripts>
  </Frame>
</Ui>"#;

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
const BROKEN_TEMPLATE_LUA: &str = r#"
        CreateFrame('Frame', 'ReuseBrokenOne', UIParent, 'ReuseBrokenTemplate')
        CreateFrame('Frame', 'ReuseBrokenTwo', UIParent, 'ReuseBrokenTemplate')
    "#;

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
#[test]
fn xml_script_broken_template_warns_when_reused() {
    let env = WowLuaEnv::new().expect("Lua environment");
    install_collector(&env);
    install_error_recorder(&env);
    let fixture = write_fixture(
        "ReuseProbe",
        "## Title: ReuseProbe\nprobe.xml\n",
        &[("probe.xml", BROKEN_TEMPLATE_XML)],
    );
    let _ = load_fixture(&env, &fixture);
    env.exec(BROKEN_TEMPLATE_LUA).expect("create reuse frames");
    assert_eq!(recorded_error_count(&env), 1);
    let warnings = drain_and_capture(&env);
    assert_eq!(warnings.len(), 2);
    assert!(warnings[0].contains("*UnknownFile:4_OnLoad"));
    assert_eq!(
        warnings[1],
        "Frame ReuseBrokenTwo: Attempt to reuse function 0 with different environment"
    );
}

const INHERITED_ANCHOR_XML: &str = r#"<Ui>
  <Frame name="AnchorT" virtual="true"><Anchors><Anchor point="CENTER" relativeTo="UIParent"/></Anchors></Frame>
  <Frame name="MissingAnchorT" virtual="true"><Anchors><Anchor point="CENTER" relativeTo="MissingAnchorTarget"/></Anchors></Frame>
  <Frame name="OuterTemplate" virtual="true">
    <Frames><Frame name="OuterChild"><Scripts><OnLoad>
      CreateFrame('Frame', 'AnchorSpawn', UIParent, 'AnchorT')
      CreateFrame('Frame', 'MissingSpawn', UIParent, 'MissingAnchorT')
    </OnLoad></Scripts></Frame></Frames>
  </Frame>
  <Frame name="OuterInstance" parent="UIParent" inherits="OuterTemplate" />
</Ui>"#;

#[test]
fn inherited_child_callback_create_frame_applies_its_template_anchor() {
    let env = WowLuaEnv::new().expect("Lua environment");
    install_collector(&env);
    let fixture = write_fixture(
        "AnchorDeferProbe",
        "## Title: AnchorDeferProbe\nprobe.xml\n",
        &[("probe.xml", INHERITED_ANCHOR_XML)],
    );
    let _ = load_fixture(&env, &fixture);
    let ok: (bool, bool, i32, i32) = env
        .eval(
            r#"
        local point, relativeTo = AnchorSpawn:GetPoint()
        return point == 'CENTER', relativeTo == UIParent,
            AnchorSpawn:GetNumPoints(), MissingSpawn:GetNumPoints()
    "#,
        )
        .expect("anchor spawn state");
    assert_eq!(ok, (true, true, 1, 0));
    assert_eq!(
        drain_and_capture(&env),
        vec!["MissingSpawn: Couldn't find relative frame: MissingAnchorTarget"]
    );
}

fn configure_reload_probe(env: &mut WowLuaEnv) -> Fixture {
    let fixture = write_fixture(
        "ReloadProbe",
        "## Title: ReloadProbe\nA.lua\nprobe.xml\n",
        &[
            ("A.lua", "ReloadRuns = (ReloadRuns or 0) + 1\n"),
            (
                "probe.xml",
                r#"<Ui>
  <Frame name="ReloadDecl" intrinsic="true" />
  <OldUnknown />
</Ui>"#,
            ),
        ],
    );
    let toc = fixture.toc.clone();
    env.set_reload_loader(move |env, _| {
        load_addon(&env.loader_env(), &toc)
            .map(|_| ())
            .map_err(|e| wow_ui_sim::Error::Other(e.to_string()))
    });
    fixture
}

#[test]
fn reload_keeps_duplicate_tracking_per_load_and_retires_xml_state() {
    let mut env = WowLuaEnv::new().expect("Lua environment");
    let fixture = configure_reload_probe(&mut env);
    install_collector(&env);
    let _ = load_fixture(&env, &fixture);
    let xml_path = fixture.toc.parent().unwrap().join("probe.xml");
    std::fs::write(
        &xml_path,
        r#"<Ui>
  <ReloadDecl />
</Ui>"#,
    )
    .expect("rewrite reload xml");
    env.state().borrow_mut().ui_reload_requested = true;
    assert!(env.service_reload(&mut None).expect("service reload"));
    install_collector(&env);
    assert_eq!(
        drain_and_capture(&env),
        vec!["Unrecognized XML: ReloadDecl"]
    );
}

#[test]
fn create_frame_line_rejected_and_valid_tainted_frame_allowed() {
    let env = WowLuaEnv::new().expect("Lua environment");
    install_collector(&env);
    let fixture = write_fixture(
        "TaintLineProbe",
        "## Title: TaintLineProbe\nprobe.lua\n",
        &[(
            "probe.lua",
            r#"local okLine, errLine = pcall(CreateFrame, "Line")
assert(not okLine, "CreateFrame must reject a Line type")
assert(errLine == "CreateFrame(): Unknown frame type 'Line'\nLua Taint: TaintLineProbe", tostring(errLine))
local okFrame, frame = pcall(CreateFrame, "Frame", "ValidTaintedFrame")
assert(okFrame and frame:GetObjectType() == "Frame", tostring(frame))
TaintLineProbeOk = true
"#,
        )],
    );
    let _ = load_fixture(&env, &fixture);
    let passed: bool = env
        .eval("return TaintLineProbeOk == true")
        .expect("line probe result");
    assert!(
        passed,
        "Line must fail with tainted error while Frame succeeds"
    );
    assert_eq!(drain_and_capture(&env), vec!["Unknown frame type: Line"]);
}

#[test]
fn xml_diagnostics_honor_source_location_lookup_cvar() {
    let env = WowLuaEnv::new().expect("Lua environment");
    install_collector(&env);
    env.exec("C_CVar.SetCVar('enableSourceLocationLookup', '1')")
        .expect("enable source location lookup");
    let located = write_fixture(
        "LocationProbe",
        "## Title: LocationProbe\nprobe.xml\n",
        &[("probe.xml", "<Ui>\n  <LocationUnknown />\n</Ui>")],
    );
    load_fixture(&env, &located);
    assert_eq!(
        drain_and_capture(&env),
        vec!["Interface/AddOns/LocationProbe/probe.xml:2 Unrecognized XML: LocationUnknown"]
    );
    env.exec("CapturedWarnings = {}")
        .expect("clear captured warnings");
    env.exec("C_CVar.SetCVar('enableSourceLocationLookup', '0')")
        .expect("disable source location lookup");
    let bare = write_fixture(
        "LocationOff",
        "## Title: LocationOff\nprobe.xml\n",
        &[("probe.xml", "<Ui>\n  <BareUnknown />\n</Ui>")],
    );
    load_fixture(&env, &bare);
    assert_eq!(
        drain_and_capture(&env),
        vec!["Unrecognized XML: BareUnknown"]
    );
}

#[test]
fn xml_script_tag_outside_the_schema_warns() {
    let env = WowLuaEnv::new().expect("Lua environment");
    install_collector(&env);
    let fixture = write_fixture(
        "SignalProbe",
        "## Title: SignalProbe\nprobe.xml\n",
        &[(
            "probe.xml",
            r#"<Ui><Frame name="SignalProbeFrame"><Scripts><OnSignal/></Scripts></Frame></Ui>"#,
        )],
    );
    load_fixture(&env, &fixture);
    assert_eq!(drain_and_capture(&env), vec!["Unrecognized XML: OnSignal"]);
}

#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
const MISSING_FRAME_TEMPLATES: &str = r#"<Ui>
  <Frame name="HalfTemplate" inherits="NoSuchParent, GoodTemplate" virtual="true">
    <Size x="31" y="17"/>
    <Frames>
      <Frame parentKey="Inner" inherits="NoSuchInner"/>
    </Frames>
  </Frame>
  <Frame name="GoodTemplate" virtual="true">
    <KeyValues><KeyValue key="good" value="true" type="boolean"/></KeyValues>
    <Scripts><OnLoad>GoodLoads = (GoodLoads or 0) + 1</OnLoad></Scripts>
  </Frame>
  <Frame name="MissingOwner" inherits="NoSuchFrame, GoodTemplate">
    <Frames>
      <Frame parentKey="Child" inherits="NoSuchChild"/>
    </Frames>
  </Frame>
  <Frame name="HalfOwner" inherits="HalfTemplate"/>
</Ui>"#;

/// Clean-room answer 682: the frame is made, and the warning has the place of the node with the
/// bad `inherits`, also when that node is a template. Its declaration gives no warning.
#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
#[test]
fn an_xml_frame_with_an_unknown_template_is_made_with_a_warning() {
    let mut warnings =
        load_source_location_warnings("FrameTypoProbe", &[("probe.xml", MISSING_FRAME_TEMPLATES)]);
    warnings.sort();
    let expected = [
        (2, "NoSuchParent"),
        (5, "NoSuchInner"),
        (12, "NoSuchFrame"),
        (14, "NoSuchChild"),
    ];
    let mut expected = expected.map(|(line, name)| {
        format!(
            "Interface/AddOns/FrameTypoProbe/probe.xml:{line} Couldn't find inherited node: {name}"
        )
    });
    expected.sort();
    assert_eq!(warnings, expected);
}

/// Clean-room answer 682, points 1 to 4.
#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
#[test]
fn create_frame_refuses_an_unknown_template() {
    let env = WowLuaEnv::new().expect("Lua environment");
    install_collector(&env);
    let files = [("probe.xml", MISSING_FRAME_TEMPLATES)];
    let toc = "## Title: FrameTypoProbe\nprobe.xml\n";
    load_fixture(&env, &write_fixture("FrameTypoProbe", toc, &files));
    drain_and_capture(&env);
    env.exec(
        "assert(MissingOwner.good and MissingOwner.Child and HalfOwner.good and HalfOwner.Inner)",
    )
    .expect("the XML frames exist");
    // A chunk of its own: to read a global of the addon taints the rest of the chunk.
    env.exec(
        r#"
        CapturedWarnings = {}
        GoodLoads = 0
        local function refused(list, text, frameType)
            local ok, message = pcall(CreateFrame, frameType or "Frame", "RefusedFrame", nil, list)
            assert(not ok and message == text, tostring(message))
            assert(RefusedFrame == nil and GoodLoads == 0, "nothing of the frame exists")
        end
        local missing = "CreateFrame(): Couldn't find inherited node '%s'\nNo Lua Taint"
        for _, list in ipairs({ "Missing", "GoodTemplate, Missing", "Missing,AlsoMissing" }) do
            refused(list, missing:format(list))
        end
        -- The frame type is checked last.
        refused("Missing", missing:format("Missing"), "NoSuchType")

        local ok, message = pcall(CreateFrameWithOptions,
            { frameType = "Frame", name = "RefusedFrame", inherits = { "GoodTemplate", "Missing" } })
        assert(not ok and message:find("^CreateFrameWithOptions%(%): Couldn't find inherited node '"), message)
        assert(RefusedFrame == nil and GoodLoads == 0)

        local function addon()
            return pcall(CreateFrame, "Frame", nil, nil, "Missing")
        end
        debug.setobjecttaint(addon, "TypoAddon")
        ok, message = addon()
        assert(not ok and message == "CreateFrame(): Couldn't find inherited node 'Missing'\nLua Taint: TypoAddon",
            tostring(message))

        -- An unknown name in the template itself does not stop the frame.
        local half = CreateFrame("Frame", nil, nil, "HalfTemplate")
        assert(half.good and half.Inner and half:GetWidth() == 31 and GoodLoads == 1)
        "#,
    )
    .expect("check the refusals");
    let mut warnings = drain_and_capture(&env);
    warnings.sort();
    assert_eq!(
        warnings,
        [
            "Couldn't find inherited node: NoSuchInner",
            "Couldn't find inherited node: NoSuchParent",
        ]
    );
}
