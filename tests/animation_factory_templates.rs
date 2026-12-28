//! Real TOC/XML animation templates and CreateAnimation item 43 boundaries.
use crate::common::{blizzard_ui_dir, load_blizzard_addon_lua_files};
use wow_ui_sim::loader::load_addon;
use wow_ui_sim::lua_api::WowLuaEnv;

fn load_fixture(env: &WowLuaEnv, xml: &str) -> tempfile::TempDir {
    let addon = tempfile::tempdir().unwrap();
    std::fs::write(
        addon.path().join("FactoryTemplates.toc"),
        "## Title: FactoryTemplates\ntemplates.xml\n",
    )
    .unwrap();
    std::fs::write(addon.path().join("templates.xml"), xml).unwrap();
    load_addon(
        &env.loader_env(),
        &addon.path().join("FactoryTemplates.toc"),
    )
    .unwrap();
    addon
}

const ANIMATION_IDENTITY_XML: &str = r#"<Ui>
      <Animation name="FactoryBase" virtual="true" duration="0.5" order="3" startDelay="0.125">
        <KeyValues><KeyValue key="marker" value="base" type="string"/></KeyValues>
        <Scripts><OnLoad>self.loaded = (self.loaded or 0) + 1</OnLoad></Scripts>
      </Animation>
      <Alpha name="FactoryAlpha" virtual="true" inherits="FactoryBase" parentKey="TemplateIdentity"
          duration="1.25" fromAlpha="0.25" toAlpha="0.75" childKey="Target">
        <KeyValues>
          <KeyValue key="marker" value="derived" type="string"/>
          <KeyValue key="shared" value="FactoryMarker" type="global"/>
          <KeyValue key="enabled" value="true" type="boolean"/>
        </KeyValues>
        <Scripts>
          <OnLoad inherit="prepend">
            assert(self.loaded == 1 and self.marker == "derived")
            assert(self.shared == FactoryMarker and self.enabled)
            assert(self:GetDuration() == 1.25 and self:GetOrder() == 3)
            assert(self:GetTarget() == self:GetRegionParent().Target)
            self.loaded = self.loaded + 1
          </OnLoad>
          <OnUpdate>self.updated = true</OnUpdate>
          <OnFinished>self.finished = (self.finished or 0) + 1</OnFinished>
        </Scripts>
      </Alpha>
      <Frame name="FactoryTargetOwner" parent="UIParent">
        <Layers><Layer><Texture parentKey="Target"/></Layer></Layers>
      </Frame>
    </Ui>"#;

#[test]
fn animation_templates_inherit_properties_scripts_and_instance_identity() {
    let env = WowLuaEnv::new().unwrap();
    env.exec("FactoryMarker = { value = 19 }").unwrap();
    let _addon = load_fixture(&env, ANIMATION_IDENTITY_XML);
    env.exec(
        r#"
      local owner = FactoryTargetOwner
      local group = owner:CreateAnimationGroup()
      a = group:CreateAnimation("Alpha", "FactoryActualAlpha", "FactoryAlpha")
      local b = group:CreateAnimation("Alpha", nil, "FactoryAlpha")
      assert(a ~= b and a:GetName() == "FactoryActualAlpha" and b:GetName() == nil)
      assert(FactoryActualAlpha == a and group.TemplateIdentity == nil)
      assert(FactoryBase == nil and FactoryAlpha == nil)
      assert(a:GetObjectType() == "Alpha" and a:GetParent() == group)
      assert(a.loaded == 2 and b.loaded == 2)
      local update = assert(a:GetScript("OnUpdate"))
      update(a, 0.1)
      assert(a.updated == true and b.updated == nil)
      assert(a:GetFromAlpha() == 0.25 and a:GetToAlpha() == 0.75)
      assert(a:GetStartDelay() == 0.125)
      a:SetDuration(2)
      assert(b:GetDuration() == 1.25)
      a:SetDuration(1.25)
      group:Play()
    "#,
    )
    .unwrap();
    env.fire_on_update(2.0).unwrap();
    env.exec("assert(a.finished == 1)").unwrap();
}

const GROUP_INHERITANCE_XML: &str = r#"<Ui>
      <Animation name="InlineTiming" virtual="true" duration="4" order="2">
        <KeyValues><KeyValue key="value" value="7" type="number"/></KeyValues>
        <Scripts><OnLoad>self.templateLoads = (self.templateLoads or 0) + 1</OnLoad></Scripts>
      </Animation>
      <AnimationGroup name="InheritedAnimGroup" virtual="true">
        <Animation parentKey="FromGroup" inherits="InlineTiming" duration="0.5">
          <Scripts><OnLoad inherit="prepend">
            assert(self.templateLoads == 1 and self.value == 7)
            assert(self:GetDuration() == 0.5 and self:GetParent().FromGroup == self)
            self.ready = true
          </OnLoad></Scripts>
        </Animation>
      </AnimationGroup>
      <Frame name="InlineFactoryOwner" parent="UIParent">
        <Animations><AnimationGroup parentKey="Group" inherits="InheritedAnimGroup">
          <Animation parentKey="Own" inherits="InlineTiming" duration="0.75" order="5"/>
          <Scripts><OnLoad>
            assert(self.FromGroup.ready and self.Own.templateLoads == 1)
            assert(self.Own:GetDuration() == 0.75 and self.Own:GetOrder() == 5)
            self.ready = true
          </OnLoad></Scripts>
        </AnimationGroup></Animations>
      </Frame>
    </Ui>"#;

#[test]
fn animation_templates_keep_inline_overrides_and_group_inheritance() {
    let env = WowLuaEnv::new().unwrap();
    let _addon = load_fixture(&env, GROUP_INHERITANCE_XML);
    env.exec(
        r#"
      local g = InlineFactoryOwner.Group
      assert(g.ready and select('#', g:GetAnimations()) == 2)
      assert(g.FromGroup:GetOrder() == 2 and g.Own.value == 7)
      assert(g.FromGroup:GetParent() == g and g.Own:GetParent() == g)
    "#,
    )
    .unwrap();
}

#[test]
fn animation_templates_reject_missing_literal_names_before_creation() {
    let env = WowLuaEnv::new().unwrap();
    let _addon = load_fixture(
        &env,
        r#"<Ui><Animation name="FactoryTiming" virtual="true" duration="0.75" order="4"/></Ui>"#,
    );
    env.exec(r#"
      local owner = CreateFrame('Frame')
      for _, group in ipairs({owner:CreateAnimationGroup(), owner:CreateAnimationGroup('NamedGroup')}) do
        local existing = group:CreateAnimation()
        local prefix = group:GetName() or 'AnimationGroup'
        for _, name in ipairs({'NotRegistered', ' FactoryTiming', 'FactoryTiming ', 'FactoryTiming, FactoryTiming'}) do
          local ok, err = pcall(group.CreateAnimation, group, 'Animation', 'FailedTemplateInstance', name)
          local expected = prefix .. ':CreateAnimation(): Couldn\'t find inherited node "' .. name .. '"'
          assert(not ok and err == expected, tostring(err))
          assert(select('#', group:GetAnimations()) == 1 and group:GetAnimations() == existing)
          assert(FailedTemplateInstance == nil)
        end
        local mixed = group:CreateAnimation('Animation', nil, 'fAcToRyTiMiNg')
        assert(mixed:GetDuration() == 0.75 and mixed:GetOrder() == 4)
      end
    "#).unwrap();
}

#[test]
fn animation_templates_accept_a_declared_virtual_font_node() {
    let env = WowLuaEnv::new().unwrap();
    let _addon = load_fixture(
        &env,
        r#"<Ui>
      <Font name="FactoryVirtualFont" virtual="true" font="Fonts\FRIZQT__.TTF" height="17"/>
    </Ui>"#,
    );
    env.exec(
        r#"
      local g = CreateFrame('Frame'):CreateAnimationGroup()
      local a = g:CreateAnimation('Alpha', 'FromFontNode', 'factoryvirtualfont')
      assert(a:GetObjectType() == 'Alpha' and a:GetName() == 'FromFontNode')
      assert(a:GetParent() == g and FromFontNode == a)
      assert(select('#', g:GetAnimations()) == 1 and g:GetAnimations() == a)

      local ok, err = pcall(g.CreateAnimation, g, 'Alpha', 'MissingFontNode', 'UnregisteredFontTemplate')
      local expected = 'AnimationGroup:CreateAnimation(): Couldn\'t find inherited node "UnregisteredFontTemplate"'
      assert(not ok and err == expected, tostring(err))
      assert(select('#', g:GetAnimations()) == 1 and g:GetAnimations() == a)
      assert(MissingFontNode == nil)
    "#,
    )
    .unwrap();
}

const MISSING_DESCENDANT_XML: &str = r#"<Ui>
      <Animation name="MissingBase" virtual="true" inherits="MissingParent" duration="2" order="3"/>
      <Animation name="MissingAncestor" virtual="true" inherits="MissingBase" duration="4" order="5"/>
    </Ui>"#;

const CHECK_MISSING_DESCENDANT_CREATION: &str = r#"
      local owner = CreateFrame('Frame')
      local g = owner:CreateAnimationGroup()
      local cases = {
        { template = 'MissingBase', duration = 2, order = 3 },
        { template = 'MissingAncestor', duration = 4, order = 5 },
      }
      for index, case in ipairs(cases) do
        local vacatedName = 'MissingVacantGlobal' .. index
        _G[vacatedName] = nil
        local before = select('#', g:GetAnimations())
        local ok, a = pcall(g.CreateAnimation, g, 'Animation', vacatedName, case.template)
        assert(ok and a ~= nil, tostring(a))
        assert(a:GetObjectType() == 'Animation' and a:GetName() == vacatedName)
        assert(a:GetParent() == g and a:GetRegionParent() == owner)
        assert(a:GetDuration() == case.duration and a:GetOrder() == case.order)
        assert(_G[vacatedName] == a)
        local after = select('#', g:GetAnimations())
        assert(after == before + 1 and select(after, g:GetAnimations()) == a)

        local heldName = 'MissingHeldGlobal' .. index
        local sentinel = { retained = heldName }
        _G[heldName] = sentinel
        local okHeld, b = pcall(g.CreateAnimation, g, 'Animation', heldName, case.template)
        assert(okHeld and b ~= nil and b ~= sentinel, tostring(b))
        assert(b:GetObjectType() == 'Animation' and b:GetName() == heldName)
        assert(b:GetParent() == g and b:GetDuration() == case.duration and b:GetOrder() == case.order)
        assert(_G[heldName] == sentinel)
        local finalCount = select('#', g:GetAnimations())
        assert(finalCount == after + 1 and select(finalCount, g:GetAnimations()) == b)
      end
    "#;

#[test]
fn animation_templates_keep_missing_descendant_instances_and_warn() {
    let env = WowLuaEnv::new().unwrap();
    let _addon = load_fixture(&env, MISSING_DESCENDANT_XML);
    capture_animation_inheritance_warnings(&env);
    env.exec(CHECK_MISSING_DESCENDANT_CREATION).unwrap();
    env.fire_on_update(0.016).unwrap();
    env.exec(
        r#"assert(#AnimationInheritanceWarnings == 4)
      for _, message in ipairs(AnimationInheritanceWarnings) do
        assert(message == "Couldn't find inherited node: MissingParent", message)
      end"#,
    )
    .unwrap();
}

#[test]
fn animation_templates_accept_a_registered_frame() {
    let env = WowLuaEnv::new().unwrap();
    let _addon = load_fixture(
        &env,
        r#"<Ui>
      <Animation name="FactoryFrameBase" virtual="true" duration="1.5"/>
      <Frame name="FactoryFrame" virtual="true" inherits="FactoryFrameBase">
        <KeyValues><KeyValue key="marker" value="frame node" type="string"/></KeyValues>
      </Frame>
    </Ui>"#,
    );
    env.exec(
        r#"
      local g = CreateFrame('Frame'):CreateAnimationGroup()
      local a = g:CreateAnimation('Alpha', 'FromFrameNode', 'factoryframe')
      assert(a:GetObjectType() == 'Alpha' and a:GetParent() == g)
      assert(FromFrameNode == a and FactoryFrame == nil)
      assert(a:GetDuration() == 1.5 and a.marker == 'frame node')
      assert(select('#', g:GetAnimations()) == 1 and g:GetAnimations() == a)
    "#,
    )
    .unwrap();
}

fn capture_animation_inheritance_warnings(env: &WowLuaEnv) {
    env.exec(
        r#"
      AnimationInheritanceWarnings = {}
      local listener = CreateFrame('Frame')
      listener:RegisterEvent('LUA_WARNING')
      listener:SetScript('OnEvent', function(_, _, message)
        if message:find('^Recursively inherited node') or message:find("^Couldn't find inherited node") then
          table.insert(AnimationInheritanceWarnings, message)
        end
      end)
    "#,
    )
    .unwrap();
}

#[test]
fn animation_templates_append_despite_a_traversal_cycle() {
    let env = WowLuaEnv::new().unwrap();
    let _addon = load_fixture(
        &env,
        r#"<Ui>
      <Animation name="CycleA" virtual="true" inherits="CycleB" duration="2"/>
      <Animation name="CycleB" virtual="true" inherits="cYcLeA" order="4"/>
    </Ui>"#,
    );
    capture_animation_inheritance_warnings(&env);
    env.exec(
        r#"
      local g = CreateFrame('Frame'):CreateAnimationGroup()
      local first = g:CreateAnimation()
      local a = g:CreateAnimation('Animation', 'CycleInstance', 'CycleA')
      assert(a ~= first and a:GetParent() == g and CycleInstance == a)
      assert(select('#', g:GetAnimations()) == 2 and select(2, g:GetAnimations()) == a)
      assert(a:GetDuration() == 2 and a:GetOrder() == 4)
    "#,
    )
    .unwrap();
    env.fire_on_update(0.016).unwrap();
    env.exec(
        r#"assert(#AnimationInheritanceWarnings == 1 and
        AnimationInheritanceWarnings[1] == 'Recursively inherited node: cYcLeA')"#,
    )
    .unwrap();
}

/// The client evaluates `return function(self, elapsed) BODY end` once when it applies the script.
/// This body closes the function first, so its probe runs while the template is active. The other
/// clients of the simulator evaluate the same text as arguments of `SetScript`.
const ACTIVE_TEMPLATE_XML: &str = r#"<Ui>
      <Animation name="FactoryActive" virtual="true" duration="3">
        <KeyValues><KeyValue key="marker" value="7" type="number"/></KeyValues>
        <Scripts><OnUpdate>end, FactoryProbe(), function()</OnUpdate></Scripts>
      </Animation>
    </Ui>"#;

#[test]
fn animation_templates_reject_an_active_entry_before_creation() {
    let env = WowLuaEnv::new().unwrap();
    let _addon = load_fixture(&env, ACTIVE_TEMPLATE_XML);
    env.exec(
        r#"
      local g = CreateFrame('Frame'):CreateAnimationGroup()
      local attempts, ok, err, count, existing = 0
      function FactoryProbe()
        attempts = attempts + 1
        ok, err = pcall(g.CreateAnimation, g, 'Animation', 'RecursiveInstance', 'fAcToRyAcTiVe')
        count, existing = select('#', g:GetAnimations()), g:GetAnimations()
      end
      local a = g:CreateAnimation('Animation', nil, 'FactoryActive')
      assert(attempts == 1, 'probe calls: ' .. attempts)
      local expected = 'AnimationGroup:CreateAnimation(): Recursively inherited node "fAcToRyAcTiVe"'
      assert(not ok and err == expected, tostring(err))
      assert(count == 1 and existing == a and RecursiveInstance == nil)
      assert(a:GetDuration() == 3 and a.marker == 7)
      assert(type(a:GetScript('OnUpdate')) == 'function')
      FactoryProbe = function() end
      local b = g:CreateAnimation('Animation', nil, 'FactoryActive')
      assert(b ~= a and b.marker == 7 and select('#', g:GetAnimations()) == 2)
    "#,
    )
    .unwrap();
}

#[test]
fn animation_templates_include_taint_when_formatting_an_entry_error() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(r#"
      forceinsecure()
      loadstring([[
        local source = assert(debug.getstacktaint())
        local g = CreateFrame('Frame'):CreateAnimationGroup()
        local ok, err = pcall(g.CreateAnimation, g, 'Animation', nil, 'TaintedMissing')
        local expected = 'AnimationGroup:CreateAnimation(): Couldn\'t find inherited node "TaintedMissing"\nLua Taint: ' .. source
        assert(not ok and err == expected, tostring(err))
        assert(select('#', g:GetAnimations()) == 0)
      ]])()
    "#).unwrap();
}

#[test]
fn animation_templates_apply_flipbook_properties_without_changing_requested_type() {
    let env = WowLuaEnv::new().unwrap();
    let _addon = load_fixture(
        &env,
        r#"<Ui>
      <FlipBook name="FactoryFlipbook" virtual="true" duration="2" flipBookRows="3"
         flipBookColumns="4" flipBookFrames="9" smoothing="IN"/>
    </Ui>"#,
    );
    env.exec(
        r#"
      local g = CreateFrame("Frame"):CreateAnimationGroup()
      local a = g:CreateAnimation("FlipBook", "FlipInstance", "FactoryFlipbook")
      assert(a:GetObjectType() == "FlipBook" and a:GetName() == "FlipInstance")
      assert(a:GetFlipBookRows() == 3 and a:GetFlipBookColumns() == 4)
      assert(a:GetFlipBookFrames() == 9 and a:GetDuration() == 2)
      assert(a:GetSmoothing() == "IN")
      local generic = g:CreateAnimation(nil, nil, "FactoryFlipbook")
      assert(generic:GetObjectType() == "Animation" and generic:GetName() == nil)
    "#,
    )
    .unwrap();
}

/// A plain Animation has no method for the attributes of the other types.
#[test]
fn a_plain_animation_takes_only_the_common_attributes_of_a_typed_template() {
    let env = WowLuaEnv::new().unwrap();
    let _addon = load_fixture(
        &env,
        r#"<Ui>
      <Alpha name="FactoryPlainAlpha" virtual="true" duration="2" fromAlpha="0" toAlpha="1"/>
      <Translation name="FactoryPlainTranslation" virtual="true" duration="2" offsetX="5" offsetY="6"/>
      <TextureCoordTranslation name="FactoryPlainCoord" virtual="true" duration="2" offsetX="1" offsetY="1"/>
      <Scale name="FactoryPlainScale" virtual="true" duration="2" fromScaleX="1" fromScaleY="1"
         toScaleX="2" toScaleY="2"><Origin point="TOP"/></Scale>
      <Rotation name="FactoryPlainRotation" virtual="true" duration="2" degrees="90"/>
      <VertexColor name="FactoryPlainColor" virtual="true" duration="2">
        <StartColor r="1" g="0" b="0"/><EndColor r="0" g="1" b="0"/>
      </VertexColor>
      <Path name="FactoryPlainPath" virtual="true" duration="2" curve="SMOOTH">
        <ControlPoints><ControlPoint offsetX="1" offsetY="2"/></ControlPoints>
      </Path>
    </Ui>"#,
    );
    env.exec(
        r#"
      local g = CreateFrame("Frame"):CreateAnimationGroup()
      for _, kind in ipairs({ "Alpha", "Translation", "Coord", "Scale", "Rotation", "Color", "Path" }) do
        local plain = g:CreateAnimation(nil, nil, "FactoryPlain" .. kind)
        assert(plain:GetObjectType() == "Animation" and plain:GetDuration() == 2, kind)
      end
      local x, y = g:CreateAnimation("Translation", nil, "FactoryPlainTranslation"):GetOffset()
      assert(x == 5 and y == 6)
      assert(g:CreateAnimation("Rotation", nil, "FactoryPlainRotation"):GetDegrees() == 90)
    "#,
    )
    .unwrap();
}

#[test]
fn animation_template_registry_is_cleared_for_a_new_environment() {
    {
        let env = WowLuaEnv::new().unwrap();
        let _addon = load_fixture(
            &env,
            r#"<Ui><Animation name="EnvironmentLocalAnimation" virtual="true" duration="2"/></Ui>"#,
        );
        env.exec("local g = CreateFrame('Frame'):CreateAnimationGroup(); assert(g:CreateAnimation(nil, nil, 'EnvironmentLocalAnimation'):GetDuration() == 2)").unwrap();
    }
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
      local g = CreateFrame("Frame"):CreateAnimationGroup()
      assert(not pcall(g.CreateAnimation, g, nil, nil, "EnvironmentLocalAnimation"))
      assert(select('#', g:GetAnimations()) == 0)
    "#,
    )
    .unwrap();
}

const STOCK_OFFSET_XML: &str = r#"<Ui>
      <Frame name="OffsetFixture" parent="UIParent">
        <Size x="10" y="10"/>
        <Anchors><Anchor point="CENTER"/></Anchors>
        <Animations><AnimationGroup parentKey="Swing">
          <Animation parentKey="Move" inherits="PointsOffsetAnimationTemplate" duration="1">
            <KeyValues><KeyValue key="offsetFromX" value="-30" type="number"/></KeyValues>
          </Animation>
        </AnimationGroup></Animations>
      </Frame>
    </Ui>"#;

const CHECK_STOCK_OFFSET: &str = r#"
      local swing = OffsetFixture.Swing
      -- On its own frame: its OnUpdate runs too, although its group does not play.
      local made = CreateFrame("Frame"):CreateAnimationGroup():CreateAnimation("Animation", nil, "PointsOffsetAnimationTemplate")
      for name, method in pairs(PointsOffsetAnimationMixin) do
        assert(swing.Move[name] == method and made[name] == method, name)
      end
      local x, y = swing.Move:GetOffsetFrom()
      assert(x == -30 and y == 0, "the key value of the instance is not kept")
      swing:Play()
"#;

/// `Blizzard_EncounterWarnings` moves its text and icons with this template.
#[test]
#[cfg(not(feature = "client-wrath"))]
fn the_stock_points_offset_template_gives_its_mixin_and_moves_the_target() {
    let env = WowLuaEnv::new().unwrap();
    let ui = blizzard_ui_dir();
    load_blizzard_addon_lua_files(&env, &ui, "Blizzard_SharedXMLBase", &["MathUtil.lua"]);
    load_blizzard_addon_lua_files(&env, &ui, "Blizzard_SharedXML", &["AnimationTemplates.lua"]);
    let stock = ui.join("Blizzard_SharedXML/AnimationTemplates.xml");
    let templates = std::fs::read_to_string(&stock).unwrap();
    let start = templates
        .find("<Animation name=\"PointsOffsetAnimationTemplate\"")
        .unwrap();
    let end = start + templates[start..].find("</Animation>").unwrap() + "</Animation>".len();
    let _templates = load_fixture(&env, &format!("<Ui>{}</Ui>", &templates[start..end]));
    let _fixture = load_fixture(&env, STOCK_OFFSET_XML);
    env.exec(CHECK_STOCK_OFFSET).unwrap();
    // The OnUpdate of the animation reads the progress of the tick before.
    env.fire_on_update(0.5).unwrap();
    env.fire_on_update(0.0).unwrap();
    let x: f64 = env
        .eval("return (select(4, OffsetFixture:GetPoint(1)))")
        .unwrap();
    assert_eq!(x, -15.0, "the target must be half way");
}
