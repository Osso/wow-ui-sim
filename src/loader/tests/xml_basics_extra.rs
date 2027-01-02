use super::*;

#[test]
fn xml_file_locale_annotations_load_only_selected_scripts_and_includes() {
    let env = WowLuaEnv::new().unwrap();
    let addon = tempfile::tempdir().unwrap();
    let root = addon.path();
    std::fs::write(root.join("LocaleProbe.toc"), "LocaleProbe.xml\n").unwrap();
    std::fs::write(
        root.join("LocaleProbe.xml"),
        r#"<Ui>
            <Script file="enUS.lua [AllowLoadTextLocale enUS]"/>
            <Script file="deDE.lua [AllowLoadTextLocale deDE]"/>
            <Include file="enUS.xml [AllowLoadTextLocale enUS]"/>
            <Include file="extra.lua [AllowLoadTextLocale enUS]"/>
            <Include file="deDE.xml [AllowLoadTextLocale deDE]"/>
        </Ui>"#,
    )
    .unwrap();
    std::fs::write(root.join("enUS.lua"), "_G.XML_LOCALE_ORDER = 'script'\n").unwrap();
    std::fs::write(
        root.join("deDE.lua"),
        "_G.XML_LOCALE_ORDER = 'wrong script'\n",
    )
    .unwrap();
    std::fs::write(
        root.join("enUS.xml"),
        r#"<Ui><Script>_G.XML_LOCALE_ORDER = _G.XML_LOCALE_ORDER .. ',include'</Script></Ui>"#,
    )
    .unwrap();
    std::fs::write(
        root.join("deDE.xml"),
        r#"<Ui><Script>_G.XML_LOCALE_ORDER = 'wrong include'</Script></Ui>"#,
    )
    .unwrap();

    std::fs::write(
        root.join("extra.lua"),
        "_G.XML_LOCALE_ORDER = _G.XML_LOCALE_ORDER .. ',lua include'\n",
    )
    .unwrap();
    let result = load_addon(&env.loader_env(), &root.join("LocaleProbe.toc")).unwrap();
    assert!(result.warnings.is_empty(), "{:?}", result.warnings);
    assert_eq!(
        env.eval::<String>("return XML_LOCALE_ORDER").unwrap(),
        "script,include,lua include"
    );
}

#[test]
fn xml_process_time_excludes_script_file_load_time() {
    let env = WowLuaEnv::new().unwrap();
    let temp_dir = tempfile::tempdir().unwrap();
    let xml_path = temp_dir.path().join("root.xml");
    let lua_path = temp_dir.path().join("large.lua");
    let lua_body = (0..2_000)
        .map(|index| format!("_G.__xml_timing_value = {index}\n"))
        .collect::<String>();

    std::fs::write(&xml_path, r#"<Ui><Script file="large.lua"/></Ui>"#).unwrap();
    std::fs::write(&lua_path, lua_body).unwrap();

    let addon_table = env.create_addon_table().unwrap();
    let ctx = AddonContext::new(
        env.lua(),
        "TestAddon",
        addon_table,
        temp_dir.path(),
        false,
        false,
    )
    .unwrap();
    let mut timing = LoadTiming::default();
    load_xml_file(
        &env.loader_env(),
        &xml_path,
        &ctx,
        &mut timing,
        &mut Vec::new(),
    )
    .unwrap();

    assert!(
        timing.lua_exec_time > timing.xml_process_time,
        "external <Script> Lua time should not be double-counted as XML process time: {timing:?}"
    );
}

#[cfg(feature = "retail-12-1-0")]
#[test]
fn patch_12_1_aura_widgets_parse_as_xml_elements() {
    let ctx = load_test_xml(
        "patch-12-1-aura-widget-tags",
        r#"
        <Ui xmlns="http://www.blizzard.com/wow/ui/">
            <AuraContainer name="Patch121AuraContainerTemplate" virtual="true"/>
            <AuraButton name="Patch121AuraButtonTemplate" virtual="true"/>
            <ManagedAuraContainer name="Patch121ManagedAuraContainerTemplate" virtual="true"/>
        </Ui>
        "#,
    );

    ctx.assert_lua_true(
        "return CreateFrame('AuraContainer', nil, UIParent, 'Patch121AuraContainerTemplate'):GetObjectType() == 'AuraContainer'",
        "AuraContainer XML tag should register a virtual template",
    );
    ctx.assert_lua_true(
        "return CreateFrame('AuraButton', nil, UIParent, 'Patch121AuraButtonTemplate'):GetObjectType() == 'AuraButton'",
        "AuraButton XML tag should register a virtual template",
    );
    ctx.assert_lua_true(
        "return CreateFrame('ManagedAuraContainer', nil, UIParent, 'Patch121ManagedAuraContainerTemplate'):GetObjectType() == 'ManagedAuraContainer'",
        "ManagedAuraContainer XML tag should register a virtual template",
    );
}

// Preserve 03786f864's simulator policy outside authenticated Wrath 12340.
#[cfg(not(feature = "client-wrath"))]
#[test]
fn missing_xml_include_reports_path_to_lua_error_handler() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        __xml_errors = {}
        seterrorhandler(function(message)
            table.insert(__xml_errors, message)
        end)
        "#,
    )
    .unwrap();

    let temp_dir = tempfile::tempdir().unwrap();
    let xml_path = temp_dir.path().join("root.xml");
    let missing_path = temp_dir.path().join("missing.xml");
    std::fs::write(
        &xml_path,
        r#"<Ui>
        <Include file="missing.xml"/>
    </Ui>"#,
    )
    .unwrap();

    let addon_table = env.create_addon_table().unwrap();
    let ctx = AddonContext::new(
        env.lua(),
        "TestAddon",
        addon_table,
        temp_dir.path(),
        false,
        false,
    )
    .unwrap();
    let result = load_xml_file(
        &env.loader_env(),
        &xml_path,
        &ctx,
        &mut LoadTiming::default(),
        &mut Vec::new(),
    );

    assert!(
        result.is_err(),
        "missing XML include should fail the XML load"
    );

    let captured: String = env
        .eval("return table.concat(__xml_errors, [[\n---\n]])")
        .unwrap();
    assert!(
        captured.contains(&missing_path.display().to_string()),
        "Lua error should include missing include path, got: {captured}"
    );
    assert!(
        !captured
            .lines()
            .any(|line| line == "IO error: No such file or directory (os error 2)"),
        "Lua error should not be the old pathless IO message: {captured}"
    );
}

#[test]
fn test_hidden_xml_parent_does_not_hide_child_shown_flag() {
    let ctx = load_test_xml(
        "hidden-parent-child-shown",
        r#"
        <Ui xmlns="http://www.blizzard.com/wow/ui/">
            <Frame name="HiddenParent" parent="UIParent" hidden="true">
                <Frames>
                    <Frame name="HiddenParentChild"/>
                </Frames>
            </Frame>
        </Ui>
        "#,
    );

    ctx.assert_lua_true(
        "return HiddenParent ~= nil and HiddenParentChild ~= nil",
        "frames should exist",
    );
    ctx.assert_lua_true(
        "return HiddenParent:IsShown() == false",
        "parent should start hidden",
    );
    ctx.assert_lua_true(
        "return HiddenParentChild:IsShown() == true",
        "child should keep its own shown flag even when parent starts hidden",
    );
    ctx.assert_lua_true(
        "return HiddenParentChild:IsVisible() == false",
        "child should not be effectively visible while parent is hidden",
    );
}

#[test]
fn fontstring_font_attribute_applies_font_object() {
    let t = load_test_xml(
        "fontstring-font-attribute",
        r#"
        <Ui xmlns="http://www.blizzard.com/wow/ui/">
            <Frame name="FontAttributeParent" parent="UIParent">
                <Layers>
                    <Layer level="OVERLAY">
                        <FontString parentKey="Text" font="GameFontNormal"/>
                    </Layer>
                </Layers>
            </Frame>
        </Ui>
        "#,
    );

    t.assert_lua_true(
        "return (function() local font = FontAttributeParent.Text:GetFont(); return font == [[Fonts\\FRIZQT__.TTF]] end)()",
        "FontString font attribute should apply the named font object",
    );
}

#[test]
fn layer_fontstring_without_anchors_uses_justify_h_default_point() {
    let ctx = load_test_xml(
        "layer-fontstring-justify-h-default-anchor",
        r#"
        <Ui xmlns="http://www.blizzard.com/wow/ui/">
            <Frame name="DefaultFontStringAnchorParent" parent="UIParent" hidden="true">
                <Size><AbsDimension x="200" y="100"/></Size>
                <Anchors><Anchor point="CENTER"/></Anchors>
                <Layers>
                    <Layer level="ARTWORK">
                        <FontString name="$parentLeftTop"      inherits="GameFontNormal" text="LT" justifyH="LEFT"   justifyV="TOP"/>
                        <FontString name="$parentLeftMiddle"   inherits="GameFontNormal" text="LM" justifyH="LEFT"   justifyV="MIDDLE"/>
                        <FontString name="$parentLeftBottom"   inherits="GameFontNormal" text="LB" justifyH="LEFT"   justifyV="BOTTOM"/>
                        <FontString name="$parentCenterTop"    inherits="GameFontNormal" text="CT" justifyH="CENTER" justifyV="TOP"/>
                        <FontString name="$parentCenterMiddle" inherits="GameFontNormal" text="CM" justifyH="CENTER" justifyV="MIDDLE"/>
                        <FontString name="$parentCenterBottom" inherits="GameFontNormal" text="CB" justifyH="CENTER" justifyV="BOTTOM"/>
                        <FontString name="$parentRightTop"     inherits="GameFontNormal" text="RT" justifyH="RIGHT"  justifyV="TOP"/>
                        <FontString name="$parentRightMiddle"  inherits="GameFontNormal" text="RM" justifyH="RIGHT"  justifyV="MIDDLE"/>
                        <FontString name="$parentRightBottom"  inherits="GameFontNormal" text="RB" justifyH="RIGHT"  justifyV="BOTTOM"/>
                    </Layer>
                </Layers>
            </Frame>
        </Ui>
        "#,
    );

    ctx.assert_lua_str(
        r#"
        return (function()
            local cases = {
                { DefaultFontStringAnchorParentLeftTop, "LEFT" },
                { DefaultFontStringAnchorParentLeftMiddle, "LEFT" },
                { DefaultFontStringAnchorParentLeftBottom, "LEFT" },
                { DefaultFontStringAnchorParentCenterTop, "CENTER" },
                { DefaultFontStringAnchorParentCenterMiddle, "CENTER" },
                { DefaultFontStringAnchorParentCenterBottom, "CENTER" },
                { DefaultFontStringAnchorParentRightTop, "RIGHT" },
                { DefaultFontStringAnchorParentRightMiddle, "RIGHT" },
                { DefaultFontStringAnchorParentRightBottom, "RIGHT" },
            }

            local results = {}
            for index, case in ipairs(cases) do
                local region, expected = case[1], case[2]
                local point, relativeTo, relativePoint, x, y = region:GetPoint(1)
                results[index] = tostring(
                    region:GetNumPoints() == 1
                        and point == expected
                        and relativeTo == DefaultFontStringAnchorParent
                        and relativePoint == expected
                        and x == 0
                        and y == 0
                )
            end

            return table.concat(results, "|")
        end)()
        "#,
        "true|true|true|true|true|true|true|true|true",
    );
}

#[test]
fn layer_fontstring_size_variants_keep_justify_h_default_points() {
    let ctx = load_test_xml(
        "layer-fontstring-size-variants",
        r#"
        <Ui xmlns="http://www.blizzard.com/wow/ui/">
            <Frame name="FontStringSizeVariantParent" parent="UIParent" hidden="true">
                <Layers>
                    <Layer level="ARTWORK">
                        <FontString name="$parentNoSize" inherits="GameFontNormal" text="NoSize" justifyH="LEFT"/>
                        <FontString name="$parentWidthOnly" inherits="GameFontNormal" text="WidthOnly" justifyH="RIGHT">
                            <Size x="160"/>
                        </FontString>
                        <FontString name="$parentHeightOnly" inherits="GameFontNormal" text="HeightOnly" justifyH="CENTER">
                            <Size y="36"/>
                        </FontString>
                        <FontString name="$parentWidthHeight" inherits="GameFontNormal" text="WidthHeight" justifyH="LEFT">
                            <Size x="180" y="40"/>
                        </FontString>
                    </Layer>
                </Layers>
            </Frame>
        </Ui>
        "#,
    );

    ctx.assert_lua_str(
        r#"
        return (function()
            local cases = {
                { FontStringSizeVariantParentNoSize, "LEFT", nil, nil },
                { FontStringSizeVariantParentWidthOnly, "RIGHT", 160, nil },
                { FontStringSizeVariantParentHeightOnly, "CENTER", nil, 36 },
                { FontStringSizeVariantParentWidthHeight, "LEFT", 180, 40 },
            }

            local results = {}
            for index, case in ipairs(cases) do
                local region, expectedPoint, expectedWidth, expectedHeight =
                    case[1], case[2], case[3], case[4]
                local point, relativeTo, relativePoint = region:GetPoint(1)
                local widthMatches = expectedWidth == nil or region:GetWidth() == expectedWidth
                local heightMatches = expectedHeight == nil or region:GetHeight() == expectedHeight
                results[index] = tostring(
                    region:GetNumPoints() == 1
                        and point == expectedPoint
                        and relativeTo == FontStringSizeVariantParent
                        and relativePoint == expectedPoint
                        and widthMatches
                        and heightMatches
                )
            end

            return table.concat(results, "|")
        end)()
        "#,
        "true|true|true|true",
    );
}

#[test]
fn layer_fontstring_explicit_anchors_remain_authoritative() {
    let ctx = load_test_xml(
        "layer-fontstring-explicit-anchors",
        r#"
        <Ui xmlns="http://www.blizzard.com/wow/ui/">
            <Frame name="FontStringExplicitAnchorParent" parent="UIParent" hidden="true">
                <Layers>
                    <Layer level="ARTWORK">
                        <FontString name="$parentTop" inherits="GameFontNormal" text="Top" justifyH="RIGHT">
                            <Anchors><Anchor point="TOP"/></Anchors>
                        </FontString>
                        <FontString name="$parentBottom" inherits="GameFontNormal" text="Bottom" justifyH="LEFT">
                            <Anchors><Anchor point="BOTTOM"/></Anchors>
                        </FontString>
                        <FontString name="$parentLeft" inherits="GameFontNormal" text="Left" justifyH="RIGHT">
                            <Anchors><Anchor point="LEFT"/></Anchors>
                        </FontString>
                        <FontString name="$parentRight" inherits="GameFontNormal" text="Right" justifyH="LEFT">
                            <Anchors><Anchor point="RIGHT"/></Anchors>
                        </FontString>
                        <FontString name="$parentTopLeft" inherits="GameFontNormal" text="TopLeft" justifyH="RIGHT">
                            <Anchors><Anchor point="TOPLEFT"/></Anchors>
                        </FontString>
                    </Layer>
                </Layers>
            </Frame>
        </Ui>
        "#,
    );

    ctx.assert_lua_str(
        r#"
        return (function()
            local cases = {
                { FontStringExplicitAnchorParentTop, "TOP" },
                { FontStringExplicitAnchorParentBottom, "BOTTOM" },
                { FontStringExplicitAnchorParentLeft, "LEFT" },
                { FontStringExplicitAnchorParentRight, "RIGHT" },
                { FontStringExplicitAnchorParentTopLeft, "TOPLEFT" },
            }

            local results = {}
            for index, case in ipairs(cases) do
                local region, expected = case[1], case[2]
                local point, relativeTo, relativePoint, x, y = region:GetPoint(1)
                results[index] = tostring(
                    region:GetNumPoints() == 1
                        and point == expected
                        and relativeTo == FontStringExplicitAnchorParent
                        and relativePoint == expected
                        and x == 0
                        and y == 0
                )
            end

            return table.concat(results, "|")
        end)()
        "#,
        "true|true|true|true|true",
    );
}

#[test]
fn test_xml_font_redefinition_keeps_font_object_metatable_methods() {
    let ctx = load_test_xml(
        "font-object-redefinition-methods",
        r#"
        <Ui xmlns="http://www.blizzard.com/wow/ui/">
            <Font name="GameFontNormal" font="Fonts\FRIZQT__.TTF" height="12"/>
        </Ui>
        "#,
    );

    ctx.assert_lua_true(
        r#"
        (function()
            local mt = getmetatable(GameFontNormal)
            local index = mt and mt.__index
            GameFontNormal:SetShadowColor(0.1, 0.2, 0.3, 0.4)
            return type(index) == "table" and type(index.SetShadowColor) == "function"
                and type(GameFontNormal.SetShadowColor) == "function"
        end)()
        "#,
        "XML Font definitions should use the same Font object surface as CreateFont",
    );
}

#[test]
fn test_font_objects_share_metatable_mutations() {
    let ctx = load_test_xml(
        "font-object-shared-metatable",
        r#"
        <Ui xmlns="http://www.blizzard.com/wow/ui/">
            <Font name="SharedFontOne" font="Fonts\FRIZQT__.TTF" height="12"/>
            <Font name="SharedFontTwo" font="Fonts\FRIZQT__.TTF" height="12"/>
        </Ui>
        "#,
    );

    ctx.assert_lua_true(
        r#"
        (function()
            getmetatable(SharedFontOne).__index.ExtraFontMethod = function() return "ok" end
            return getmetatable(SharedFontOne) == getmetatable(SharedFontTwo)
                and SharedFontTwo:ExtraFontMethod() == "ok"
        end)()
        "#,
        "Font objects should share metatable additions by object type",
    );
}

#[test]
fn test_empty_script_tag_clears_inherited_handler() {
    let ctx = load_test_xml(
        "empty-script-clears-inherited-handler",
        r#"
        <Ui xmlns="http://www.blizzard.com/wow/ui/">
            <Frame name="BaseClearScriptTemplate" virtual="true">
                <Scripts>
                    <OnUpdate>_G.CLEAR_SCRIPT_BASE = true</OnUpdate>
                </Scripts>
            </Frame>
            <Frame name="DerivedClearScriptTemplate" inherits="BaseClearScriptTemplate" virtual="true">
                <Scripts>
                    <OnUpdate></OnUpdate>
                </Scripts>
            </Frame>
            <Frame name="ClearScriptFrame" parent="UIParent" inherits="DerivedClearScriptTemplate"/>
        </Ui>
        "#,
    );

    ctx.assert_lua_true(
        "return ClearScriptFrame:GetScript('OnUpdate') == nil",
        "An explicit empty XML script tag should clear the inherited handler",
    );
}

#[test]
fn test_empty_runtime_template_script_clears_intrinsic_handler() {
    let ctx = load_test_xml(
        "empty-runtime-template-script-clears-intrinsic-handler",
        r#"
        <Ui xmlns="http://www.blizzard.com/wow/ui/">
            <Frame name="IntrinsicClearScriptFrame" intrinsic="true">
                <Scripts>
                    <OnUpdate>_G.CLEAR_SCRIPT_INTRINSIC = true</OnUpdate>
                </Scripts>
            </Frame>
            <Frame name="DerivedRuntimeClearScriptTemplate" inherits="IntrinsicClearScriptFrame" virtual="true">
                <Scripts>
                    <OnUpdate></OnUpdate>
                </Scripts>
            </Frame>
        </Ui>
        "#,
    );

    ctx.env
        .exec(r#"CreateFrame("Frame", "RuntimeClearScriptFrame", UIParent, "DerivedRuntimeClearScriptTemplate")"#)
        .unwrap();

    ctx.assert_lua_true(
        "return RuntimeClearScriptFrame:GetScript('OnUpdate') == nil",
        "An explicit empty runtime template script tag should clear an intrinsic handler",
    );
}

const REGION_ENUM_ATTRIBUTES_XML: &str = r#"
        <Ui>
            <Slider name="EnumInvalidSlider" orientation="invalid"/>
            <Slider name="EnumHorizontalSlider" orientation="horizontal"/>
            <StatusBar name="EnumVerticalStatusBar" orientation="vertical"/>
            <StatusBar name="EnumHorizontalStatusBar" orientation="HORIZONTAL"/>
            <StatusBar name="EnumDefaultStatusBar"/>
            <Frame name="RegionEnumFrame"><Layers><Layer>
                <FontString parentKey="First" justifyh="left" justifyv="BOTTOM"/>
                <FontString parentKey="Second" justifyH="RIGHT" justifyV="top"/>
                <FontString parentKey="Third" justifyh="invalid" justifyv="invalid"/>
                <Texture parentKey="Add" alphamode="add"/>
                <Texture parentKey="Mod" alphaMode="MOD"/>
                <Texture parentKey="Default" alphamode="invalid"/>
            </Layer></Layers></Frame>
        </Ui>
    "#;

#[test]
fn xml_region_enum_attributes_use_native_spelling_and_defaults() {
    let t = load_test_xml("region-enum-attributes", REGION_ENUM_ATTRIBUTES_XML);
    t.env
        .exec(
            r#"
        local f = assert(RegionEnumFrame)
        assert(f.First:GetJustifyH() == 'LEFT' and f.First:GetJustifyV() == 'BOTTOM')
        assert(f.Second:GetJustifyH() == 'RIGHT' and f.Second:GetJustifyV() == 'TOP')
        assert(f.Third:GetJustifyH() == 'CENTER' and f.Third:GetJustifyV() == 'MIDDLE')
        assert(f.Add:GetBlendMode() == 'ADD' and f.Mod:GetBlendMode() == 'MOD')
        assert(f.Default:GetBlendMode() == 'BLEND')
        assert(EnumInvalidSlider:GetOrientation() == 'VERTICAL')
        assert(EnumHorizontalSlider:GetOrientation() == 'HORIZONTAL')
        local statusBarOrientation = EnumVerticalStatusBar:GetOrientation()
        assert(statusBarOrientation == 'VERTICAL', 'Expected VERTICAL StatusBar, got ' .. statusBarOrientation)
        assert(EnumHorizontalStatusBar:GetOrientation() == 'HORIZONTAL')
        assert(EnumDefaultStatusBar:GetOrientation() == 'HORIZONTAL')
    "#,
        )
        .unwrap();
}

#[test]
fn xml_frame_keeps_animation_groups_from_every_section() {
    let t = load_test_xml(
        "repeated-animation-sections",
        r#"
        <Ui>
            <Frame name="MultiAnimationFrame">
                <Animations><AnimationGroup parentKey="Pulse" looping="bounce"/></Animations>
                <Animations><AnimationGroup parentKey="Repeat" looping="REPEAT"/></Animations>
                <Animations><AnimationGroup parentKey="Once" looping="invalid"/></Animations>
            </Frame>
        </Ui>
    "#,
    );
    t.env
        .exec(
            r#"
        local frame = assert(MultiAnimationFrame)
        assert(frame.Pulse:GetLooping() == 'BOUNCE')
        assert(frame.Repeat:GetLooping() == 'REPEAT')
        assert(frame.Once:GetLooping() == 'NONE')
        assert(select('#', frame:GetAnimationGroups()) == 3)
    "#,
        )
        .unwrap();
}

#[test]
fn an_xml_frame_makes_each_inherited_animation_group_once() {
    let t = load_test_xml(
        "inherited-animation-groups",
        r#"
        <Ui>
            <Frame name="PulseBaseTemplate" virtual="true">
                <Animations><AnimationGroup parentKey="Base"/></Animations>
            </Frame>
            <Frame name="PulseTemplate" virtual="true" inherits="PulseBaseTemplate">
                <Animations><AnimationGroup parentKey="Pulse"/></Animations>
            </Frame>
            <Frame name="PulseFrame" inherits="PulseTemplate">
                <Animations><AnimationGroup parentKey="Own"/></Animations>
                <Frames><Frame parentKey="Child" inherits="PulseTemplate"/></Frames>
            </Frame>
        </Ui>
    "#,
    );
    t.env
        .exec(
            r#"
        local base, pulse, own, extra = PulseFrame:GetAnimationGroups()
        assert(base == PulseFrame.Base and pulse == PulseFrame.Pulse, "templates first")
        assert(own == PulseFrame.Own and extra == nil, "one group for each element")
        assert(select('#', PulseFrame.Child:GetAnimationGroups()) == 2)
    "#,
        )
        .unwrap();
}

const PIXEL_GRID_XML: &str = r#"
        <Ui>
            <Texture name="GridTemplate" virtual="true" snapToPixelGrid="true" texelSnappingBias="0.25"/>
            <Button name="GridButtonTemplate" virtual="true">
                <Layers><Layer>
                    <Texture parentKey="Own" snapToPixelGrid="true" texelSnappingBias="0.25"/>
                    <Texture parentKey="Inherited" inherits="GridTemplate"/>
                    <Texture parentKey="Other" inherits="GridTemplate" snapToPixelGrid="false" texelSnappingBias="0"/>
                    <Texture parentKey="Plain"/>
                    <MaskTexture parentKey="Mask"/>
                    <Texture parentKey="Clamped" texelSnappingBias="1.5"/>
                </Layer></Layers>
                <NormalTexture parentKey="Normal" snapToPixelGrid="true" texelSnappingBias="0.25"/>
            </Button>
            <Button name="GridButton" inherits="GridButtonTemplate"/>
            <StatusBar name="GridBar">
                <BarTexture snapToPixelGrid="true" texelSnappingBias="0.25"/>
            </StatusBar>
        </Ui>
"#;

#[test]
fn a_texture_takes_the_pixel_grid_attributes_of_its_xml() {
    let t = load_test_xml("pixel-grid-attributes", PIXEL_GRID_XML);
    t.env
        .exec(
            r#"
        local function check(texture, snap, bias, label)
            assert(texture:IsSnappingToPixelGrid() == snap, label .. ": snap")
            assert(texture:GetTexelSnappingBias() == bias, label .. ": bias")
        end
        local made = CreateFrame("Button", nil, UIParent, "GridButtonTemplate")
        for label, button in pairs({loaded = GridButton, made = made}) do
            check(button.Own, true, 0.25, label .. " own")
            check(button.Inherited, true, 0.25, label .. " inherited")
            check(button.Other, false, 0, label .. " other")
            check(button:GetNormalTexture(), true, 0.25, label .. " state texture")
        end
        check(GridBar:GetStatusBarTexture(), true, 0.25, "bar")
    "#,
        )
        .unwrap();
}

/// Clean-room answer 478, Q2: the constructor values, and the range of the setter.
#[test]
fn a_new_texture_snaps_to_the_pixel_grid_with_the_native_bias() {
    let t = load_test_xml("pixel-grid-defaults", PIXEL_GRID_XML);
    t.env
        .exec(
            r#"
        local frame = CreateFrame("Frame")
        local bar = CreateFrame("StatusBar")
        bar:SetStatusBarTexture("Interface\\Buttons\\WHITE8X8")
        local new = {frame:CreateTexture(), frame:CreateMaskTexture(), frame:CreateLine(),
            bar:GetStatusBarTexture(), GridButton.Plain, GridButton.Mask}
        assert(#new == 6)
        for index, texture in ipairs(new) do
            assert(texture:IsSnappingToPixelGrid(), index)
            local bias = texture:GetTexelSnappingBias()
            assert(bias ~= 0.3 and math.abs(bias - 0.300000011920929) < 1e-12, index)
        end
        assert(GridButton.Clamped:GetTexelSnappingBias() == 1)
        local texture = new[1]
        texture:SetTexelSnappingBias(-2)
        assert(texture:GetTexelSnappingBias() == 0)
        texture:SetTexelSnappingBias(2)
        texture:SetSnapToPixelGrid(false)
        assert(texture:GetTexelSnappingBias() == 1 and not texture:IsSnappingToPixelGrid())
        local ok, message = pcall(texture.SetTexelSnappingBias, texture, "no number")
        assert(not ok and message:find("Usage: self:SetTexelSnappingBias(bias)", 1, true))
        assert(texture:GetTexelSnappingBias() == 1)
    "#,
        )
        .unwrap();
}

const TWO_LEVEL_GROUPS_XML: &str = r#"
    <Ui>
        <Script>GroupBaseMixin = {base = true}; GroupTopMixin = {top = true}</Script>
        <AnimationGroup name="GroupBase" virtual="true" parentKey="baseKey" parentArray="Groups"
            looping="REPEAT" setToFinalAlpha="true" mixin="GroupBaseMixin">
            <Alpha parentKey="FromBase"/>
        </AnimationGroup>
        <AnimationGroup name="GroupTop" virtual="true" parentKey="topKey" parentArray="Groups"
            looping="sometimes" inherits="GroupBase"
            mixin="GroupTopMixin">
            <Alpha parentKey="FromTop"/>
        </AnimationGroup>
        <AnimationGroup name="GroupLoop" virtual="true" parentKey="loopKey" inherits="GroupLoop"/>
        <AnimationGroup name="GroupBounce" virtual="true" parentKey="bounceKey" looping="BOUNCE"/>
        <Frame name="GroupHostTemplate" virtual="true">
            <Layers><Layer>
                <Texture parentKey="Tex"><Animations><AnimationGroup inherits="GroupTop"/></Animations></Texture>
                <FontString parentKey="Text"><Animations><AnimationGroup inherits="GroupTop"/></Animations></FontString>
            </Layer></Layers>
            <Animations>
                <AnimationGroup inherits="GroupTop"/>
                <AnimationGroup inherits="GroupTop" parentKey="own" looping="BOUNCE" setToFinalAlpha="false"/>
                <AnimationGroup inherits="GroupLoop"/>
                <AnimationGroup inherits="GroupBase GroupBounce,GroupMissing" parentKey="list"/>
            </Animations>
        </Frame>
        <Frame name="GroupHost" inherits="GroupHostTemplate"/>
    </Ui>
"#;

#[test]
fn an_animation_group_takes_the_values_of_every_template_level() {
    let t = load_test_xml("two-level-animation-groups", TWO_LEVEL_GROUPS_XML);
    t.env
        .exec(
            r#"
        local function check(owner, label)
            local group = assert(owner.topKey, label .. ": key of the last level")
            assert(owner.baseKey == group, label .. ": key of the base")
            assert(#owner.Groups == 2 and owner.Groups[1] == group and owner.Groups[2] == group,
                label .. ": array")
            assert(group:GetLooping() == "REPEAT", label .. ": looping")
            assert(group:IsSetToFinalAlpha(), label .. ": final alpha")
            assert(group.base and group.top, label .. ": mixins")
            assert(group.FromBase and group.FromTop, label .. ": animations")
            assert(#{group:GetAnimations()} == 2, label .. ": each animation once")
        end
        local made = CreateFrame("Frame", nil, UIParent, "GroupHostTemplate")
        for label, host in pairs({loaded = GroupHost, made = made}) do
            check(host.Tex, label .. " texture")
            check(host.Text, label .. " font string")
            assert(host.own:GetLooping() == "BOUNCE", label .. ": own looping")
            assert(not host.own:IsSetToFinalAlpha(), label .. ": own final alpha")
            assert(host.topKey == host.own and host.loopKey, label .. ": last group has the key")
            assert(#host.Groups == 5 and host.Groups[1] == host.Groups[2], label .. ": all groups")
            assert(host.Groups[1]:GetLooping() == "REPEAT", label .. ": invalid looping value")
            assert(host.list:GetLooping() == "BOUNCE" and host.list:IsSetToFinalAlpha(), label .. ": list")
            assert(host.bounceKey == host.list and host.baseKey == host.list, label .. ": list keys")
        end
        local group = made:CreateAnimationGroup(nil, "GroupTop")
        assert(group:GetLooping() == "REPEAT" and group:IsSetToFinalAlpha() and group.FromBase)
        assert(made.topKey == group and made.baseKey == group and #made.Groups == 7, "factory keys")
        assert(not pcall(made.CreateAnimationGroup, made, nil, "GroupTop, GroupBase"), "one name")
    "#,
        )
        .unwrap();
}

/// An unknown `inherits` of an inline animation gives a warning. The animation, the other groups
/// and the other regions of the batch still load.
#[test]
fn an_animation_with_an_unknown_template_does_not_stop_the_load() {
    let t = load_test_xml(
        "missing-animation-template",
        r##"
        <Ui xmlns="http://www.blizzard.com/wow/ui/">
            <Alpha name="AnimSecondLevel" virtual="true" inherits="AnimMissing" duration="2"/>
            <AnimationGroup name="AnimLoop" virtual="true"><Alpha inherits="AnimLoopA"/></AnimationGroup>
            <Alpha name="AnimLoopA" virtual="true" inherits="AnimLoopB"/>
            <Alpha name="AnimLoopB" virtual="true" inherits="AnimLoopA" duration="3"/>
            <Frame name="AnimMissingHost" parent="UIParent">
                <Layers><Layer level="ARTWORK">
                    <Texture parentKey="First">
                        <Animations><AnimationGroup parentKey="Group">
                            <Alpha parentKey="Direct" inherits="AnimMissing" duration="1"/>
                            <Alpha parentKey="Second" inherits="AnimSecondLevel"/>
                        </AnimationGroup></Animations>
                    </Texture>
                    <Texture parentKey="Last"/>
                </Layer></Layers>
                <Animations>
                    <AnimationGroup parentKey="Broken"><Alpha parentKey="Only" inherits="AnimMissing"/></AnimationGroup>
                    <AnimationGroup parentKey="Loop" inherits="AnimLoop"/>
                </Animations>
            </Frame>
        </Ui>
        "##,
    );
    t.assert_lua_str(
        r#"
        local host = AnimMissingHost
        local group = host.First.Group
        return table.concat({
            group.Direct:GetDuration(), group.Second:GetDuration(), host.Last:GetObjectType(),
            host.Broken.Only:GetObjectType(), (host.Loop:GetAnimations()):GetDuration(),
        }, " ")
        "#,
        "1 2 Texture Alpha 3",
    );
    let state = t.env.state();
    let sim = state.borrow();
    let expected = "Couldn't find inherited node: AnimMissing";
    let texts = sim.pending_warnings.iter();
    assert_eq!(texts.filter(|text| text.as_str() == expected).count(), 3);
}

/// Clean-room answer 478, Q1: a template and its element that name the same array add the region
/// twice.
#[test]
fn a_region_is_in_the_array_once_for_each_level_that_names_it() {
    let t = load_test_xml(
        "region-array-per-level",
        r##"
        <Ui xmlns="http://www.blizzard.com/wow/ui/">
            <Texture name="ArrayTexture" virtual="true" parentArray="Textures"/>
            <FontString name="ArrayText" virtual="true" parentArray="Texts"/>
            <Frame name="ArrayTemplate" virtual="true">
                <Layers><Layer level="ARTWORK">
                    <Texture parentKey="Tex" inherits="ArrayTexture" parentArray="Textures"/>
                    <FontString parentKey="Text" inherits="ArrayText" parentArray="Texts"/>
                </Layer></Layers>
            </Frame>
            <Frame name="ArrayHost" parent="UIParent" inherits="ArrayTemplate"/>
        </Ui>
        "##,
    );
    t.assert_lua_str(
        r#"
        local function describe(host)
            local textures, texts = host.Textures, host.Texts
            return table.concat({
                #textures, tostring(textures[1] == host.Tex and textures[2] == host.Tex),
                #texts, tostring(texts[1] == host.Text and texts[2] == host.Text),
            }, " ")
        end
        local made = CreateFrame("Frame", nil, UIParent, "ArrayTemplate")
        return describe(ArrayHost) .. " | " .. describe(made)
        "#,
        "2 true 2 true | 2 true 2 true",
    );
}

/// Clean-room answer 478, Q1: each name of a list loads completely, so a base that two names
/// share applies twice, and its second load wins over the first name.
#[test]
fn a_base_that_two_names_of_a_list_share_applies_twice() {
    let t = load_test_xml(
        "shared-template-base",
        r##"
        <Ui xmlns="http://www.blizzard.com/wow/ui/">
            <FontString name="SharedTextBase" virtual="true" parentArray="Texts" text="base" justifyH="LEFT"/>
            <FontString name="SharedTextA" virtual="true" inherits="SharedTextBase" text="a" justifyH="RIGHT"/>
            <FontString name="SharedTextB" virtual="true" inherits="SharedTextBase"/>
            <AnimationGroup name="SharedGroupBase" virtual="true" parentArray="Groups" looping="REPEAT">
                <Alpha/>
            </AnimationGroup>
            <AnimationGroup name="SharedGroupA" virtual="true" inherits="SharedGroupBase" looping="BOUNCE"/>
            <AnimationGroup name="SharedGroupB" virtual="true" inherits="SharedGroupBase"/>
            <Frame name="SharedTemplate" virtual="true">
                <Layers><Layer level="ARTWORK">
                    <FontString parentKey="Text" inherits="SharedTextA, SharedTextB"/>
                </Layer></Layers>
                <Animations>
                    <AnimationGroup parentKey="Group" inherits="SharedGroupA, SharedGroupB"/>
                </Animations>
            </Frame>
            <Frame name="SharedHost" parent="UIParent" inherits="SharedTemplate"/>
        </Ui>
        "##,
    );
    t.assert_lua_str(
        r#"
        local function describe(host)
            return table.concat({
                host.Text:GetText(), host.Text:GetJustifyH(), #host.Texts, #host.Groups,
                host.Group:GetLooping(), select('#', host.Group:GetAnimations()),
            }, " ")
        end
        local loaded = describe(SharedHost)
        local made = describe(CreateFrame("Frame", nil, UIParent, "SharedTemplate"))
        return loaded == made and loaded or loaded .. " | " .. made
        "#,
        "base LEFT 2 2 REPEAT 2",
    );
}

/// Clean-room answer 478, Q1: a missing name of the list does not stop the group. `inherits` of
/// an animation is one name.
#[test]
fn animation_group_warns_about_a_missing_name_and_keeps_the_other_templates() {
    let t = load_test_xml("missing-animation-group-name", TWO_LEVEL_GROUPS_XML);
    let count = || {
        let state = t.env.state();
        let sim = state.borrow();
        let expected = "Couldn't find inherited node: GroupMissing";
        let texts = sim.pending_warnings.iter();
        texts.filter(|text| text.as_str() == expected).count()
    };
    let loaded = count();
    t.env
        .exec(r#"assert(CreateFrame("Frame", nil, UIParent, "GroupHostTemplate").list.FromBase)"#)
        .unwrap();
    assert_eq!((loaded, count()), (1, 2));
    let list = "GroupMissing, GroupMissing";
    let (_, missing) = crate::xml::resolve_animation_templates(Some(list));
    assert_eq!(missing.as_deref(), Some(list));
}

#[cfg(any(feature = "retail-12-0-0", feature = "client-wowforever"))]
#[test]
fn xml_fontstring_scale_mode_applies_to_template_and_instance() {
    let t = load_test_xml(
        "fontstring-scale-mode",
        r#"
        <Ui>
            <FontString name="VertexFontStringTemplate" virtual="true" scaleAnimationMode="Vertex"/>
            <Frame name="ScaleModeFrame"><Layers><Layer>
                <FontString parentKey="Vertex" inherits="VertexFontStringTemplate"/>
                <FontString parentKey="FontSize" inherits="VertexFontStringTemplate" scaleanimationmode="FontSize"/>
                <FontString parentKey="Invalid" inherits="VertexFontStringTemplate" scaleanimationmode="invalid"/>
            </Layer></Layers></Frame>
        </Ui>
    "#,
    );
    t.env
        .exec(
            r#"
        local f = assert(ScaleModeFrame)
        assert(f.Vertex:GetScaleAnimationMode() == 1)
        assert(f.FontSize:GetScaleAnimationMode() == 0)
        assert(f.Invalid:GetScaleAnimationMode() == 0)
        assert(f.GetScaleAnimationMode == nil and f.SetScaleAnimationMode == nil)
    "#,
        )
        .unwrap();
}

#[test]
fn lua_animation_factories_apply_one_literal_template_name() {
    let t = load_test_xml(
        "literal-animation-template",
        r#"
        <Ui>
            <Animation name="FactoryEaseIn" virtual="true" smoothing="IN"/>
            <Animation name="FactoryEaseOut" virtual="true" smoothing="OUT"/>
            <AnimationGroup name="FactoryRepeat" virtual="true" looping="REPEAT">
                <Animation parentKey="FromTemplate" inherits="FactoryEaseIn"/>
            </AnimationGroup>
            <AnimationGroup name="FactoryBounce" virtual="true" looping="BOUNCE"/>
        </Ui>
    "#,
    );
    t.env.exec(r#"
        local frame = CreateFrame('Frame')
        local repeatGroup = frame:CreateAnimationGroup(nil, 'FactoryRepeat')
        local bounceGroup = frame:CreateAnimationGroup(nil, 'FactoryBounce')
        assert(repeatGroup:GetLooping() == 'REPEAT' and bounceGroup:GetLooping() == 'BOUNCE')
        assert(repeatGroup.FromTemplate:GetSmoothing() == 'IN')
        assert(repeatGroup:CreateAnimation(nil, nil, 'FactoryEaseOut'):GetSmoothing() == 'OUT')
        assert(not pcall(frame.CreateAnimationGroup, frame, nil, 'FactoryRepeat,FactoryBounce'))
        assert(not pcall(repeatGroup.CreateAnimation, repeatGroup, nil, nil, 'FactoryEaseIn,FactoryEaseOut'))
        assert(select('#', frame:GetAnimationGroups()) == 2)
        assert(select('#', repeatGroup:GetAnimations()) == 2)
    "#).unwrap();
}

#[test]
fn lua_region_factories_apply_one_literal_template_name() {
    let t = load_test_xml(
        "literal-region-template",
        r#"
        <Ui>
            <Frame name="RegionKeyA" virtual="true"><KeyValues><KeyValue key="marker" type="number" value="17"/></KeyValues></Frame>
            <Frame name="RegionKeyB" virtual="true"><KeyValues><KeyValue key="marker" type="number" value="31"/></KeyValues></Frame>
        </Ui>
    "#,
    );
    t.env.exec(r#"
        local owner = CreateFrame('Frame')
        for _, method in ipairs({'CreateTexture', 'CreateFontString', 'CreateLine', 'CreateMaskTexture'}) do
            local create = owner[method]
            local a = create(owner, nil, nil, 'RegionKeyA')
            local b = create(owner, nil, nil, 'RegionKeyB')
            assert(a.marker == 17 and b.marker == 31, method)
            local n = select('#', owner:GetRegions())
            assert(not pcall(create, owner, nil, nil, 'RegionKeyA,RegionKeyB'), method)
            assert(select('#', owner:GetRegions()) == n, method)
            assert(a:GetObjectType() == method:sub(7), method)
        end
    "#).unwrap();
}

#[test]
fn slider_orientation_attribute_applies() {
    let t = load_test_xml(
        "slider-orientation-attribute",
        r#"
        <Ui xmlns="http://www.blizzard.com/wow/ui/">
            <Slider name="VerticalSlider" parent="UIParent" orientation="VERTICAL"/>
            <Slider name="DefaultOrientationSlider" parent="UIParent"/>
            <Slider name="DefaultOrientationSliderTemplate" virtual="true" enableMouse="false"/>
        </Ui>
        "#,
    );

    t.assert_lua_true(
        "return VerticalSlider:GetOrientation() == 'VERTICAL'",
        "Slider orientation attribute should seed GetOrientation",
    );
    t.env
        .exec("InheritedOrientationSlider = CreateFrame('Slider', nil, UIParent, 'DefaultOrientationSliderTemplate')")
        .unwrap();
    t.assert_lua_true(
        "return DefaultOrientationSlider:GetOrientation() == 'VERTICAL'
            and InheritedOrientationSlider:GetOrientation() == 'VERTICAL'",
        "XML sliders and runtime instances of Slider templates should default to vertical",
    );
    t.assert_lua_true(
        "return DefaultOrientationSlider:IsMouseEnabled() and InheritedOrientationSlider:IsMouseEnabled()",
        "enableMouse=\"false\" does not switch off the Slider default",
    );
}

#[test]
fn test_xml_texture_color() {
    let env = WowLuaEnv::new().unwrap();
    let temp_dir = std::env::temp_dir().join("wow-sim-test-texcolor");
    std::fs::create_dir_all(&temp_dir).unwrap();
    let xml_path = temp_dir.join("test_texcolor.xml");
    std::fs::write(
        &xml_path,
        r#"<Ui>
        <Frame name="ColorTexFrame" parent="UIParent">
            <Size x="100" y="100"/>
            <Layers><Layer level="BACKGROUND">
                <Texture name="ColorTexFrame_BG" parentKey="bg">
                    <Size x="100" y="100"/>
                    <Color r="1.0" g="0.5" b="0.25" a="0.8"/>
                </Texture>
            </Layer></Layers>
        </Frame>
    </Ui>"#,
    )
    .unwrap();

    let addon_table = env.create_addon_table().unwrap();
    let ctx =
        AddonContext::new(env.lua(), "TestAddon", addon_table, &temp_dir, false, false).unwrap();
    load_xml_file(
        &env.loader_env(),
        &xml_path,
        &ctx,
        &mut LoadTiming::default(),
        &mut Vec::new(),
    )
    .unwrap();

    assert!(
        env.eval::<bool>("return ColorTexFrame.bg ~= nil").unwrap(),
        "bg should exist"
    );
    assert!(
        env.eval::<bool>("return ColorTexFrame_BG ~= nil").unwrap(),
        "BG should exist as global"
    );
    std::fs::remove_file(&xml_path).ok();
}

#[test]
fn test_xml_virtual_frames_skipped() {
    let env = WowLuaEnv::new().unwrap();
    let temp_dir = std::env::temp_dir().join("wow-sim-test-virtual");
    std::fs::create_dir_all(&temp_dir).unwrap();
    let xml_path = temp_dir.join("test_virtual.xml");
    std::fs::write(
        &xml_path,
        r#"<Ui>
        <Frame name="VirtualTemplate" virtual="true"><Size x="200" y="100"/></Frame>
        <Frame name="ConcreteFrame" parent="UIParent" inherits="VirtualTemplate">
            <Anchors><Anchor point="CENTER"/></Anchors>
        </Frame>
    </Ui>"#,
    )
    .unwrap();

    let addon_table = env.create_addon_table().unwrap();
    let ctx =
        AddonContext::new(env.lua(), "TestAddon", addon_table, &temp_dir, false, false).unwrap();
    load_xml_file(
        &env.loader_env(),
        &xml_path,
        &ctx,
        &mut LoadTiming::default(),
        &mut Vec::new(),
    )
    .unwrap();

    assert!(
        !env.eval::<bool>("return VirtualTemplate ~= nil").unwrap(),
        "VirtualTemplate should NOT exist"
    );
    assert!(
        env.eval::<bool>("return ConcreteFrame ~= nil").unwrap(),
        "ConcreteFrame should exist"
    );
    std::fs::remove_file(&xml_path).ok();
}

#[test]
fn test_xml_multiple_anchors() {
    let t = load_test_xml(
        "test-multianchor",
        r#"<Ui>
            <Frame name="MultiAnchorFrame" parent="UIParent">
                <Anchors>
                    <Anchor point="TOPLEFT" x="10" y="-10"/>
                    <Anchor point="BOTTOMRIGHT" x="-10" y="10"/>
                </Anchors>
            </Frame>
        </Ui>"#,
    );

    assert_eq!(
        t.env
            .eval::<i32>("return MultiAnchorFrame:GetNumPoints()")
            .unwrap(),
        2
    );
    t.assert_lua_str(
        r#"
        local point, _, relPoint, x, y = MultiAnchorFrame:GetPoint(1)
        return string.format("%s,%s,%d,%d", point, relPoint, x, y)
    "#,
        "TOPLEFT,TOPLEFT,10,-10",
    );
    t.assert_lua_str(
        r#"
        local point, _, relPoint, x, y = MultiAnchorFrame:GetPoint(2)
        return string.format("%s,%s,%d,%d", point, relPoint, x, y)
    "#,
        "BOTTOMRIGHT,BOTTOMRIGHT,-10,10",
    );
}

#[test]
fn test_xml_set_all_points_keeps_explicit_anchors_authoritative() {
    let t = load_test_xml(
        "test-set-all-points-explicit-anchors",
        r#"<Ui>
            <Frame name="ExplicitAnchorParent" parent="UIParent">
                <Size x="400" y="300"/>
                <Anchors>
                    <Anchor point="CENTER"/>
                </Anchors>
                <Frames>
                    <Frame name="$parentInset" parentKey="Inset">
                        <Anchors>
                            <Anchor point="TOPLEFT" x="20" y="-30"/>
                            <Anchor point="BOTTOMRIGHT" x="-40" y="50"/>
                        </Anchors>
                    </Frame>
                    <Frame name="$parentChild" parentKey="Child" setAllPoints="true">
                        <Anchors>
                            <Anchor point="TOPLEFT" relativeTo="$parentInset" x="0" y="0"/>
                            <Anchor point="BOTTOMRIGHT" relativeTo="$parentInset" x="0" y="0"/>
                        </Anchors>
                    </Frame>
                </Frames>
            </Frame>
        </Ui>"#,
    );

    t.assert_lua_str(
        r#"
        local _, topLeftRelativeTo = ExplicitAnchorParent.Child:GetPoint(1)
        local _, bottomRightRelativeTo = ExplicitAnchorParent.Child:GetPoint(2)
        return tostring(topLeftRelativeTo == ExplicitAnchorParent.Inset)
            .. "|"
            .. tostring(bottomRightRelativeTo == ExplicitAnchorParent.Inset)
    "#,
        "true|true",
    );
}

#[cfg(feature = "retail-12-1-0")]
#[test]
fn test_patch_12_1_xml_on_update_mode_and_forbidden_aspects() {
    let t = load_test_xml(
        "test-patch-12-1-xml-forbidden-aspects",
        r#"<Ui>
            <Button name="Patch121AuraButton" parent="UIParent" onUpdateMode="disabled">
                <ForbiddenAspects>
                    <ForbiddenAspect aspect="UntrustedScriptExecution"/>
                    <ForbiddenAspect aspect="ScriptedInput"/>
                </ForbiddenAspects>
                <Scripts>
                    <OnUpdate>
                        PATCH_121_XML_ONUPDATE = (PATCH_121_XML_ONUPDATE or 0) + 1
                    </OnUpdate>
                </Scripts>
            </Button>
        </Ui>"#,
    );

    load_blizzard_shared_xml_base(&t.env);
    t.assert_lua_true(
        "FlagsUtil.IsSet(Patch121AuraButton:GetForbiddenAspects(), Enum.ForbiddenAspect.UntrustedScriptExecution)",
        "XML ForbiddenAspects should initialize the forbidden bitmask",
    );

    t.env.fire_on_update(0.016).unwrap();
    t.assert_lua_str("return tostring(PATCH_121_XML_ONUPDATE)", "nil");
}

#[cfg(feature = "retail-12-1-0")]
#[test]
fn test_patch_12_1_xml_forbidden_aspect_inheritance_modes() {
    let t = load_test_xml(
        "test-patch-12-1-xml-forbidden-aspect-inheritance",
        r#"<Ui>
            <Frame name="Patch121ParentOnlyForbidden" parent="UIParent">
                <ForbiddenAspects>
                    <ForbiddenAspect aspect="UntrustedScriptExecution"/>
                </ForbiddenAspects>
            </Frame>
            <Frame name="Patch121LayoutOnlyForbidden" parent="UIParent">
                <ForbiddenAspects>
                    <ForbiddenAspect aspect="UntrustedLayoutScriptExecution"/>
                </ForbiddenAspects>
            </Frame>
        </Ui>"#,
    );

    let inheritance_matches: bool = t
        .env
        .eval(
            r#"
            local parentMask = Patch121ParentOnlyForbidden:GetInheritableForbiddenAspects(Enum.ScriptObjectPropagationPath.Hierarchy)
            local parentLayoutMask = Patch121ParentOnlyForbidden:GetInheritableForbiddenAspects(Enum.ScriptObjectPropagationPath.Layout)
            local layoutMask = Patch121LayoutOnlyForbidden:GetInheritableForbiddenAspects(Enum.ScriptObjectPropagationPath.Layout)
            local layoutParentMask = Patch121LayoutOnlyForbidden:GetInheritableForbiddenAspects(Enum.ScriptObjectPropagationPath.Hierarchy)
            return parentMask == 4 and parentLayoutMask == 0 and layoutMask == 8 and layoutParentMask == 8
            "#,
        )
        .unwrap();

    assert!(
        inheritance_matches,
        "XML ForbiddenAspect inheritance should distinguish parent and layout propagation"
    );
}

#[test]
fn test_xml_all_script_handlers() {
    let t = load_test_xml(
        "test-allscripts",
        r#"<Ui>
            <Frame name="AllScriptsFrame" parent="UIParent">
                <Scripts>
                    <OnLoad>ONLOAD = true</OnLoad>
                    <OnEvent>ONEVENT = true</OnEvent>
                    <OnUpdate>ONUPDATE = true</OnUpdate>
                    <OnShow>ONSHOW = true</OnShow>
                    <OnHide>ONHIDE = true</OnHide>
                </Scripts>
            </Frame>
            <Button name="AllScriptsButton" parent="UIParent">
                <Scripts><OnClick>ONCLICK = true</OnClick></Scripts>
            </Button>
        </Ui>"#,
    );

    for handler in &["OnLoad", "OnEvent", "OnUpdate", "OnShow", "OnHide"] {
        t.assert_script_set("AllScriptsFrame", handler);
    }
    t.assert_script_set("AllScriptsButton", "OnClick");
}

#[test]
fn test_xml_intrinsic_onupdate_runs_during_update_tick() {
    let t = load_test_xml(
        "test-intrinsic-onupdate",
        r#"<Ui>
            <Frame name="IntrinsicOnUpdateFrame" parent="UIParent">
                <Scripts>
                    <OnUpdate intrinsicOrder="postcall">
                        INTRINSIC_ONUPDATE_COUNT = (INTRINSIC_ONUPDATE_COUNT or 0) + 1
                        if INTRINSIC_ONUPDATE_ORDER then
                            table.insert(INTRINSIC_ONUPDATE_ORDER, "intrinsic")
                        end
                    </OnUpdate>
                </Scripts>
            </Frame>
        </Ui>"#,
    );

    t.assert_lua_true(
        "return IntrinsicOnUpdateFrame:GetScript('OnUpdate') == nil",
        "inline intrinsic OnUpdate should not occupy the normal script binding",
    );

    t.env.fire_on_update(0.016).unwrap();
    t.assert_lua_str("return tostring(INTRINSIC_ONUPDATE_COUNT)", "1");

    t.env
        .exec(
            r#"
            INTRINSIC_ONUPDATE_ORDER = {}
            IntrinsicOnUpdateFrame:SetScript("OnUpdate", function()
                table.insert(INTRINSIC_ONUPDATE_ORDER, "normal")
            end)
        "#,
        )
        .unwrap();

    t.env.fire_on_update(0.016).unwrap();
    t.assert_lua_str(
        "return table.concat(INTRINSIC_ONUPDATE_ORDER, ',')",
        "normal,intrinsic",
    );
}

#[test]
fn test_intrinsic_onupdate_uses_separate_binding_from_runtime_script() {
    let t = load_test_xml(
        "test-intrinsic-onupdate-bindings",
        r#"<Ui>
            <Script>
                IntrinsicOnUpdateBindingMixin = {}
                function IntrinsicOnUpdateBindingMixin:OnIntrinsicUpdate()
                    table.insert(INTRINSIC_ONUPDATE_BINDING_ORDER, "intrinsic")
                end
            </Script>
            <Frame name="IntrinsicOnUpdateBindingFrame" parent="UIParent" mixin="IntrinsicOnUpdateBindingMixin">
                <Scripts>
                    <OnUpdate method="OnIntrinsicUpdate" intrinsicOrder="postcall"/>
                </Scripts>
            </Frame>
        </Ui>"#,
    );

    t.env.exec("INTRINSIC_ONUPDATE_BINDING_ORDER = {}").unwrap();

    t.assert_lua_true(
        "return IntrinsicOnUpdateBindingFrame:GetScript('OnUpdate') == nil",
        "GetScript should only expose the normal script binding",
    );

    t.env.fire_on_update(0.016).unwrap();
    t.assert_lua_str(
        "return table.concat(INTRINSIC_ONUPDATE_BINDING_ORDER, ',')",
        "intrinsic",
    );

    t.env
        .exec(
            r#"
            INTRINSIC_ONUPDATE_BINDING_ORDER = {}
            IntrinsicOnUpdateBindingFrame:SetScript("OnUpdate", function()
                table.insert(INTRINSIC_ONUPDATE_BINDING_ORDER, "normal")
            end)
        "#,
        )
        .unwrap();
    t.env.fire_on_update(0.016).unwrap();
    t.assert_lua_str(
        "return table.concat(INTRINSIC_ONUPDATE_BINDING_ORDER, ',')",
        "normal,intrinsic",
    );

    t.env
        .exec(
            r#"
            INTRINSIC_ONUPDATE_BINDING_ORDER = {}
            IntrinsicOnUpdateBindingFrame:SetScript("OnUpdate", nil)
        "#,
        )
        .unwrap();
    t.env.fire_on_update(0.016).unwrap();
    t.assert_lua_str(
        "return table.concat(INTRINSIC_ONUPDATE_BINDING_ORDER, ',')",
        "intrinsic",
    );

    t.env
        .exec(
            r#"
            INTRINSIC_ONUPDATE_BINDING_ORDER = {}
            IntrinsicOnUpdateBindingFrame:HookScript("OnUpdate", function()
                table.insert(INTRINSIC_ONUPDATE_BINDING_ORDER, "hook")
            end)
        "#,
        )
        .unwrap();
    t.env.fire_on_update(0.016).unwrap();
    t.assert_lua_str(
        "return table.concat(INTRINSIC_ONUPDATE_BINDING_ORDER, ',')",
        "hook,intrinsic",
    );
}

#[test]
fn test_intrinsic_template_default_script_uses_precall_binding() {
    let t = load_test_xml(
        "test-intrinsic-template-default-bindings",
        r#"<Ui>
            <Frame name="IntrinsicDefaultBase" virtual="true" intrinsic="true">
                <Scripts>
                    <OnUpdate>
                        table.insert(INTRINSIC_TEMPLATE_ORDER, "intrinsic")
                    </OnUpdate>
                </Scripts>
            </Frame>
            <Frame name="IntrinsicDefaultDerived" parent="UIParent" inherits="IntrinsicDefaultBase">
                <Scripts>
                    <OnUpdate>
                        table.insert(INTRINSIC_TEMPLATE_ORDER, "normal")
                    </OnUpdate>
                </Scripts>
            </Frame>
        </Ui>"#,
    );

    t.env
        .exec("INTRINSIC_TEMPLATE_ORDER = {}")
        .expect("seed order table");
    t.assert_lua_true(
        "return IntrinsicDefaultDerived:GetScript('OnUpdate') ~= nil",
        "derived template script should occupy the normal binding",
    );
    t.assert_lua_true(
        "return IntrinsicDefaultDerived:GetScript('OnUpdate', 0) ~= nil",
        "intrinsic template default script should occupy the precall binding",
    );

    t.env.fire_on_update(0.016).unwrap();
    t.assert_lua_str(
        "return table.concat(INTRINSIC_TEMPLATE_ORDER, ',')",
        "intrinsic,normal",
    );
}

#[test]
fn test_xml_fontstring_zero_height_uses_text_height() {
    let t = load_test_xml(
        "test-xml-fontstring-zero-height",
        r#"<Ui>
            <Frame name="ZeroHeightFontStringParent" parent="UIParent">
                <Size x="300" y="32"/>
                <Layers>
                    <Layer level="ARTWORK">
                        <FontString name="ZeroHeightFontStringLabel" parentKey="Label" text="Visible label" inherits="GameFontHighlight">
                            <Size x="260" y="0"/>
                            <Anchors>
                                <Anchor point="LEFT"/>
                            </Anchors>
                        </FontString>
                    </Layer>
                </Layers>
            </Frame>
        </Ui>"#,
    );

    t.assert_lua_true(
        "return ZeroHeightFontStringParent.Label:GetHeight() > 0",
        "FontString XML labels with explicit zero height should use their measured text height",
    );
}

const IMPLIED_ANCHOR_XML: &str = r#"<Ui xmlns="http://www.blizzard.com/wow/ui/">
    <Texture name="ImpliedAnchorTemplate" virtual="true"><Size x="16" y="16"/></Texture>
    <FontString name="ImpliedPlainFont" virtual="true"/>
    <FontString name="ImpliedLeftFont" virtual="true" justifyH="LEFT"/>
    <FontString name="ImpliedRightFont" virtual="true" justifyH="RIGHT"/>
    <FontString name="ImpliedInheritedFont" virtual="true" inherits="ImpliedRightFont"/>
    <Font name="ImpliedFontObject" font="Fonts\FRIZQT__.TTF" height="17"/>
    <Font name="ImpliedSharedName" font="Fonts\FRIZQT__.TTF" height="17"/>
    <FontString name="ImpliedSharedName" virtual="true" justifyH="LEFT" mixin="ImpliedSharedMixin"/>
    <Frame name="ImpliedAnchorHost" parent="UIParent">
        <Size x="80" y="30"/>
        <Anchors><Anchor point="CENTER"/></Anchors>
        <Layers>
            <Layer level="ARTWORK">
                <Texture parentKey="Atlas" atlas="groupfinder-button-cover" useAtlasSize="true"/>
                <Texture parentKey="Sized" hidden="true"><Size x="12" y="12"/></Texture>
                <Texture parentKey="All" setAllPoints="true"/>
                <MaskTexture parentKey="Mask" atlas="groupfinder-button-cover" useAtlasSize="true"/>
                <Texture parentKey="Anchored">
                    <Size x="12" y="12"/>
                    <Anchors><Anchor point="CENTER"/></Anchors>
                </Texture>
            </Layer>
        </Layers>
    </Frame>
    <Button name="ImpliedAnchorButton" parent="UIParent">
        <Size x="80" y="30"/>
        <Anchors><Anchor point="CENTER"/></Anchors>
        <HighlightTexture atlas="groupfinder-button-cover" useAtlasSize="true">
            <Anchors><Anchor point="CENTER"/></Anchors>
        </HighlightTexture>
    </Button>
</Ui>"#;

/// Clean-room 227: a layer Texture or MaskTexture without a point fills its
/// parent, with any size, atlas, parentKey or hidden state.
#[test]
fn layer_texture_without_anchors_fills_its_parent() {
    let t = load_test_xml("layer-texture-implied-anchors", IMPLIED_ANCHOR_XML);
    t.assert_lua_true(
        r#"(function()
            for _, key in ipairs({ "Atlas", "Sized", "All", "Mask" }) do
                local region = ImpliedAnchorHost[key]
                local point, relativeTo = region:GetPoint(1)
                assert(region:GetNumPoints() == 2, key)
                assert(point == "TOPLEFT" and relativeTo == ImpliedAnchorHost, key)
                assert(region:GetPoint(2) == "BOTTOMRIGHT", key)
                assert(region:GetWidth() == 80 and region:GetHeight() == 30, key)
            end
            local anchored = ImpliedAnchorHost.Anchored
            return anchored:GetNumPoints() == 1 and anchored:GetPoint(1) == "CENTER"
                and anchored:GetWidth() == 12
        end)()"#,
        "only a region without anchors should fill its parent",
    );
}

#[test]
fn texture_template_default_points_do_not_apply_to_plain_creation() {
    let t = load_test_xml("template-texture-implied-anchors", IMPLIED_ANCHOR_XML);
    t.assert_lua_true(
        r#"(function()
            local host = ImpliedAnchorHost
            local region = host:CreateTexture(nil, "ARTWORK", "ImpliedAnchorTemplate")
            assert(region:GetNumPoints() == 2 and region:GetWidth() == 80)
            region:ClearAllPoints()
            region:SetPoint("CENTER")
            assert(region:GetWidth() == 16, "the template size stays stored")
            local plain = host:CreateTexture()
            plain:SetAtlas("groupfinder-button-cover", true)
            return plain:GetNumPoints() == 0
        end)()"#,
        "only a template load should add the default points",
    );
}

/// Clean-room 229: `SetPoint` writes its own slot only, and edge points win over
/// `CENTER` and the stored size.
#[test]
fn center_added_to_template_default_points_keeps_the_parent_size() {
    let t = load_test_xml("template-texture-three-points", IMPLIED_ANCHOR_XML);
    t.assert_lua_true(
        r#"(function()
            local host = ImpliedAnchorHost
            for _, method in ipairs({ "CreateTexture", "CreateMaskTexture" }) do
                local region = host[method](host, nil, "ARTWORK", "ImpliedAnchorTemplate")
                region:SetSize(20, 20)
                region:SetPoint("CENTER")
                local width, height = region:GetSize()
                assert(region:GetNumPoints() == 3, method)
                assert(width == 80 and height == 30, method)
            end
            return true
        end)()"#,
        "the two default points should still size the region",
    );
}

/// Clean-room 230: the Font object wins over a font string template of its name.
#[test]
fn font_object_name_gives_no_default_point() {
    let t = load_test_xml("font-object-implied-anchor", IMPLIED_ANCHOR_XML);
    t.assert_lua_true(
        r#"(function()
            ImpliedSharedMixin = { FromTemplate = function() end }
            for _, name in ipairs({ "ImpliedFontObject", "ImpliedSharedName" }) do
                local region = ImpliedAnchorHost:CreateFontString(nil, "ARTWORK", name)
                assert(region:GetNumPoints() == 0, name)
                assert(select(2, region:GetFont()) == 17, name)
                assert(region.FromTemplate == nil, name)
            end
            return true
        end)()"#,
        "a Font object should give its font and no point",
    );
}

#[test]
fn font_string_template_gives_one_point_by_justification() {
    let t = load_test_xml("template-font-string-implied-anchor", IMPLIED_ANCHOR_XML);
    t.assert_lua_true(
        r#"(function()
            local host = ImpliedAnchorHost
            local expected = { ImpliedPlainFont = "CENTER", ImpliedLeftFont = "LEFT",
                ImpliedRightFont = "RIGHT", ImpliedInheritedFont = "RIGHT" }
            for template, side in pairs(expected) do
                local region = host:CreateFontString(nil, "ARTWORK", template)
                local point, relativeTo, relativePoint = region:GetPoint(1)
                assert(region:GetNumPoints() == 1, template)
                assert(point == side and relativePoint == side, template)
                assert(relativeTo == host, template)
                region:SetPoint("CENTER")
                assert(region:GetNumPoints() == (side == "CENTER" and 1 or 2), template)
            end
            return host:CreateFontString():GetNumPoints() == 0
        end)()"#,
        "only a font string template should add its default point",
    );
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
#[test]
fn button_slot_texture_uses_its_atlas_size_and_stays_shown() {
    let t = load_test_xml("button-slot-atlas-size", IMPLIED_ANCHOR_XML);
    t.assert_lua_true(
        r#"(function()
            local highlight = ImpliedAnchorButton:GetHighlightTexture()
            local atlas = C_Texture.GetAtlasInfo("groupfinder-button-cover")
            assert(atlas.width > 80 and atlas.height > 30, "atlas must exceed the button")
            return highlight:IsShown() and highlight:GetNumPoints() == 1
                and highlight:GetWidth() == atlas.width
                and highlight:GetHeight() == atlas.height
        end)()"#,
        "XML useAtlasSize should size a button slot texture",
    );
}

const RAW_XML_FIELDS: &str = r#"<Ui>
    <Script>
        RawReads = 0
        RawHost = setmetatable({ Real = 7 }, { __index = function()
            RawReads = RawReads + 1
            return 5
        end })
        RawMixin = setmetatable({ Own = 1 }, { __index = { Inherited = 2 } })
    </Script>
    <Frame name="RawTemplate" virtual="true" mixin="RawMixin">
        <KeyValues>
            <KeyValue key="real" value="RawHost.Real" type="global"/>
            <KeyValue key="ghost" value="RawHost.Ghost" type="global"/>
        </KeyValues>
    </Frame>
    <Frame name="RawFrame" parent="UIParent" inherits="RawTemplate">
        <Layers><Layer>
            <Texture parentKey="Tex" mixin="RawMixin">
                <KeyValues>
                    <KeyValue key="real" value="RawHost.Real" type="global"/>
                    <KeyValue key="ghost" value="RawHost.Ghost" type="global"/>
                    <KeyValue key="words" value="Reset Tree" type="global"/>
                </KeyValues>
            </Texture>
            <FontString parentKey="Text" mixin="RawMixin">
                <KeyValues>
                    <KeyValue key="real" value="RawHost.Real" type="global"/>
                    <KeyValue key="ghost" value="RawHost.Ghost" type="global"/>
                </KeyValues>
            </FontString>
        </Layer></Layers>
        <Animations>
            <AnimationGroup parentKey="Group" mixin="RawMixin">
                <KeyValues>
                    <KeyValue key="real" value="RawHost.Real" type="global"/>
                    <KeyValue key="ghost" value="RawHost.Ghost" type="global"/>
                </KeyValues>
            </AnimationGroup>
        </Animations>
    </Frame>
</Ui>"#;

/// Answer 384: the client reads the global and the mixin raw.
#[test]
fn xml_mixins_and_global_key_values_run_no_metamethod() {
    let t = load_test_xml("raw-xml-fields", RAW_XML_FIELDS);
    t.env
        .exec(
            r#"
            local function check(name, object)
                assert(object.Own == 1, name .. " Own")
                assert(object.Inherited == nil, name .. " Inherited")
                assert(object.real == 7, name .. " real")
                assert(object.ghost == nil, name .. " ghost")
            end
            check("frame", RawFrame)
            check("texture", RawFrame.Tex)
            check("text", RawFrame.Text)
            check("group", RawFrame.Group)
            check("runtime", CreateFrame("Frame", nil, UIParent, "RawTemplate"))
            assert(RawFrame.Tex.words == nil)
            assert(RawReads == 0, "a metamethod ran")
            "#,
        )
        .unwrap();
}

/// Answer 384: the client stores a `KeyValue` raw, whatever the metatable has.
#[test]
fn xml_key_values_run_no_newindex() {
    let t = load_test_xml("raw-xml-store", RAW_XML_FIELDS);
    t.env
        .exec(
            r#"
            local meta = getmetatable(CreateFrame("Frame"))
            local before, stores = meta.__newindex, 0
            meta.__newindex = function(object, key, value)
                if key == "real" then stores = stores + 1 end
                rawset(object, key, value)
            end
            local frame = CreateFrame("Frame", nil, UIParent, "RawTemplate")
            meta.__newindex = before
            assert(frame.real == 7 and stores == 0)
            "#,
        )
        .unwrap();
}

const TYPED_XML_VALUES: &str = r#"
    <KeyValue key="zero" value="0" type="number"/>
    <KeyValue key="empty" value="" type="string"/>
    <KeyValue key="emptyNumber" value="" type="number"/>
    <KeyValue key="emptyBoolean" value="" type="boolean"/>
    <KeyValue key="off" value="false" type="boolean"/>
    <KeyValue key="unknown" value="NoSuchGlobal" type="global"/>
    <KeyValue key="nameless" value="" type="global"/>
    <KeyValue key="yes" value="yes" type="Boolean"/>
    <KeyValue key="half" value="0.5" type="boolean"/>
    <KeyValue key="tenth" value="0.1" type="NUMBER"/>
    <KeyValue key="large" value="16777217" type="number"/>
    <KeyValue key="tail" value=" 5px" type="number"/>
    <KeyValue key="untyped" value="16"/>
    <KeyValue key="absent" type="number"/>
    <KeyValue key="0" value="skipped"/>
    <KeyValue key="0.5" value="skipped"/>
    <KeyValue key="7" keyType="number" value="seven"/>
    <KeyValue key="abc" keyType="number" value="skipped"/>
    <KeyValue value="skipped"/>
    <KeyValue key="" value="nameless key"/>
    <KeyValue key="named" keyType="boolean" value="false"/>
    <KeyValue key="title" keyType="Boolean" value="yes"/>
    <KeyValue key="nothing" keyType="nil" value="skipped"/>
    <KeyValue key="NoSuchGlobal" keyType="global" value="skipped"/>
    <KeyValue key="TypedZeroKey" keyType="global" value="skipped"/>
    <KeyValue key="TypedNameKey" keyType="global" value="found"/>
    <KeyValue key="cleared" value="text" type="nil"/>
    <KeyValue key="private" value="Token" type="local"/>"#;

/// Answers 386, 387 and 390: every path converts and skips in the same way.
#[test]
fn xml_key_values_convert_the_same_on_every_path() {
    let xml = format!(
        r#"<Ui>
            <Script>TypedZeroKey = 0 TypedNameKey = "foundKey"</Script>
            <Frame name="TypedTemplate" virtual="true"><KeyValues>{TYPED_XML_VALUES}</KeyValues></Frame>
            <Texture name="TypedTexture" virtual="true"><KeyValues>{TYPED_XML_VALUES}</KeyValues></Texture>
            <Frame name="TypedFrame" parent="UIParent">
                <KeyValues>{TYPED_XML_VALUES}</KeyValues>
                <Layers><Layer>
                    <Texture parentKey="Tex"><KeyValues>{TYPED_XML_VALUES}</KeyValues></Texture>
                </Layer></Layers>
            </Frame>
        </Ui>"#
    );
    let t = load_test_xml("typed-key-values", &xml);
    // Only the modern clients know the type "local"; no private value has this name.
    let private = if cfg!(modern_retail_api) {
        "nil"
    } else {
        "'Token'"
    };
    t.env
        .exec(&format!(
            r#"
            local function check(path, object)
                local function equal(key, expected)
                    local value = rawget(object, key)
                    assert(value == expected, path .. " " .. tostring(key) .. ": " .. tostring(value))
                end
                equal("zero", 0)
                equal("empty", "")
                equal("emptyNumber", 0)
                equal("emptyBoolean", false)
                equal("off", false)
                equal("unknown", nil)
                equal("nameless", nil)
                equal("yes", true)
                equal("half", false)
                equal("tenth", 0.10000000149011612)
                equal("large", 16777216)
                equal("tail", 5)
                equal("untyped", "16")
                equal("absent", nil)
                equal("0", nil)
                equal("0.5", nil)
                equal(7, "seven")
                equal("abc", nil)
                equal("", "nameless key")
                equal("named", nil)
                equal(false, "false")
                equal("title", nil)
                equal(true, "yes")
                equal("nothing", nil)
                -- An object holds its own handle at 0, which the skipped row does not replace.
                assert(rawget(object, 0) ~= "skipped", path .. " 0")
                equal("NoSuchGlobal", nil)
                equal("foundKey", "found")
                equal("cleared", nil)
                equal("private", {private})
            end
            check("frame", TypedFrame)
            check("texture", TypedFrame.Tex)
            check("runtime frame", CreateFrame("Frame", nil, UIParent, "TypedTemplate"))
            check("runtime texture", UIParent:CreateTexture(nil, "ARTWORK", "TypedTexture"))
            "#
        ))
        .unwrap();
}

/// Answer 387: an attribute has the same numbers and booleans, but no global lookup.
#[test]
fn xml_attributes_convert_as_key_values_without_a_global_lookup() {
    let attributes = r#"<Attributes>
        <Attribute name="tenth" value="0.1" type="number"/>
        <Attribute name="large" value="16777217" type="number"/>
        <Attribute name="tail" value="5px" type="number"/>
        <Attribute name="word" value="abc" type="number"/>
        <Attribute name="yes" value="yes" type="boolean"/>
        <Attribute name="off" value="off" type="Boolean"/>
        <Attribute name="global" value="UIParent" type="global"/>
        <Attribute name="empty" value=""/>
        <Attribute name="emptyNumber" value="" type="number"/>
        <Attribute name="emptyBoolean" value="" type="boolean"/>
        <Attribute name="absent" type="number"/>
        <Attribute name="nothing" value="text" type="NIL"/>
    </Attributes>"#;
    let xml = format!(
        r#"<Ui>
            <Frame name="AttributeTemplate" virtual="true">{attributes}</Frame>
            <Frame name="AttributeFrame" parent="UIParent">{attributes}</Frame>
        </Ui>"#
    );
    let t = load_test_xml("typed-attributes", &xml);
    t.env
        .exec(
            r#"
            local function check(path, frame)
                local function equal(name, expected)
                    local value = frame:GetAttribute(name)
                    assert(value == expected, path .. " " .. name .. ": " .. tostring(value))
                end
                equal("tenth", 0.10000000149011612)
                equal("large", 16777216)
                equal("tail", 5)
                equal("word", 0)
                equal("yes", true)
                equal("off", false)
                equal("global", "UIParent")
                equal("empty", "")
                equal("emptyNumber", 0)
                equal("emptyBoolean", false)
                equal("absent", nil)
                equal("nothing", nil)
            end
            check("frame", AttributeFrame)
            check("runtime", CreateFrame("Frame", nil, UIParent, "AttributeTemplate"))
            "#,
        )
        .unwrap();
}

const REGION_POINT_XML: &str = r#"
<Ui xmlns="http://www.blizzard.com/wow/ui/">
    <Texture name="RegionPointCenter" virtual="true">
        <Anchors><Anchor point="CENTER" x="5"/></Anchors>
    </Texture>
    <Texture name="RegionPointFill" virtual="true" setAllPoints="true"/>
    <FontString name="RegionPointBase" virtual="true" setAllPoints="true"/>
    <FontString name="RegionPointText" virtual="true" inherits="RegionPointBase">
        <Anchors><Anchor point="TOP"/></Anchors>
    </FontString>
    <Button name="RegionPointTemplate" virtual="true">
        <Size x="80" y="30"/>
        <Layers><Layer level="ARTWORK">
            <Texture parentKey="Added" inherits="RegionPointCenter">
                <Anchors><Anchor point="LEFT"/></Anchors>
            </Texture>
            <Texture parentKey="Replaced" inherits="RegionPointCenter">
                <Anchors><Anchor point="CENTER" x="9"/></Anchors>
            </Texture>
            <Texture parentKey="Filled" inherits="RegionPointFill">
                <Anchors><Anchor point="CENTER"/></Anchors>
            </Texture>
            <Texture parentKey="Dropped" inherits="RegionPointCenter" setAllPoints="true"/>
            <Texture parentKey="List" inherits="RegionPointFill, RegionPointCenter"/>
            <Texture parentKey="Kept" inherits="RegionPointCenter" setAllPoints="false"/>
            <Texture parentKey="Both" setAllPoints="true">
                <Anchors><Anchor point="CENTER"/></Anchors>
            </Texture>
            <FontString parentKey="Text" inherits="RegionPointText" text="x">
                <Anchors><Anchor point="LEFT"/></Anchors>
            </FontString>
        </Layer></Layers>
        <NormalTexture inherits="RegionPointFill">
            <Anchors><Anchor point="CENTER"/></Anchors>
        </NormalTexture>
    </Button>
    <Button name="RegionPointHost" parent="UIParent" inherits="RegionPointTemplate"/>
</Ui>
"#;

/// Clean-room answer 475, Q1: every node of a region adds its points, bases first.
/// `setAllPoints` drops the earlier points; a node with `<Anchors>` ignores its own.
/// `List` names no template (answer 477, Q2), so it has only the two default points.
#[test]
fn region_keeps_the_points_of_its_templates() {
    let t = load_test_xml("region-points-of-templates", REGION_POINT_XML);
    t.assert_lua_str(
        r#"
        local function points(region)
            local names = {}
            for i = 1, region:GetNumPoints() do names[i] = (region:GetPoint(i)) end
            table.sort(names)
            return table.concat(names, " ")
        end
        local function all(host)
            local out = {}
            for _, key in ipairs({"Added", "Replaced", "Filled", "Dropped", "List", "Kept", "Both", "Text"}) do
                table.insert(out, key .. ": " .. points(host[key]))
            end
            table.insert(out, "Normal: " .. points(host:GetNormalTexture()))
            table.insert(out, "x " .. select(4, host.Replaced:GetPoint(1)))
            return table.concat(out, "; ")
        end
        local loaded = all(RegionPointHost)
        local made = all(CreateFrame("Button", nil, UIParent, "RegionPointTemplate"))
        return loaded == made and loaded or loaded .. " | " .. made
        "#,
        "Added: CENTER LEFT; Replaced: CENTER; Filled: BOTTOMRIGHT CENTER TOPLEFT; \
         Dropped: BOTTOMRIGHT TOPLEFT; List: BOTTOMRIGHT TOPLEFT; Kept: CENTER; \
         Both: CENTER; Text: BOTTOMRIGHT LEFT TOP TOPLEFT; \
         Normal: BOTTOMRIGHT CENTER TOPLEFT; x 9",
    );
}

const TEXTURE_CHAIN_XML: &str = r##"
<Ui xmlns="http://www.blizzard.com/wow/ui/">
    <Script>TextureChainMixin = { Answer = function() return "mixed" end }</Script>
    <Texture name="TextureChainBase" virtual="true" parentKey="Glow" mixin="TextureChainMixin" scale="0.5" alphaMode="ADD">
        <Size x="30" y="20"/>
        <Anchors><Anchor point="LEFT" x="4"/></Anchors>
        <KeyValues><KeyValue key="fromBase" value="kept"/></KeyValues>
        <Animations><AnimationGroup parentKey="Pulse"><Alpha fromAlpha="0" toAlpha="1" duration="1"/></AnimationGroup></Animations>
        <Scripts><OnLoad>self.loaded = "loaded"</OnLoad></Scripts>
    </Texture>
    <Texture name="TextureChainMiddle" virtual="true" inherits="TextureChainBase">
        <Size x="40" y="20"/>
    </Texture>
    <Texture name="TextureChainLoopA" virtual="true" inherits="TextureChainLoopB" alpha="0"/>
    <Texture name="TextureChainLoopB" virtual="true" inherits="TextureChainLoopA" scale="2"/>
    <Frame name="TextureChainTemplate" virtual="true">
        <Size x="80" y="30"/>
        <Layers><Layer level="ARTWORK">
            <Texture parentKey="Renamed" inherits="TextureChainMiddle"/>
            <Texture inherits="TextureChainMiddle">
                <Animations><AnimationGroup parentKey="Own"><Alpha fromAlpha="0" toAlpha="1" duration="1"/></AnimationGroup></Animations>
            </Texture>
            <Texture parentKey="Loop" inherits="TextureChainLoopA"/>
        </Layer></Layers>
    </Frame>
    <Frame name="TextureChainHost" parent="UIParent" inherits="TextureChainTemplate"/>
</Ui>
"##;

/// Clean-room answer 475, Q1: a node applies its templates first, so the element gets the content
/// of every level.
#[test]
fn layer_texture_gets_the_content_of_all_template_levels() {
    let t = load_test_xml("texture-template-chain", TEXTURE_CHAIN_XML);
    t.assert_lua_str(
        r#"
        local function describe(host)
            local glow, loop = host.Glow, host.Loop
            local point, _, _, x = glow:GetPoint(1)
            return table.concat({
                glow:GetNumPoints(), point, x, glow:GetWidth(), glow:GetHeight(), glow:GetScale(),
                glow:GetBlendMode(), glow.Answer(), glow.fromBase, glow.loaded,
                type(glow.Pulse), type(glow.Own), type(host.Renamed.Pulse), type(host.Renamed.Own),
                loop:GetScale(), loop:GetAlpha(),
            }, " ")
        end
        local loaded = describe(TextureChainHost)
        local made = describe(CreateFrame("Frame", nil, UIParent, "TextureChainTemplate"))
        return loaded == made and loaded or loaded .. " | " .. made
        "#,
        "1 LEFT 4 40 20 0.5 ADD mixed kept loaded table table table nil 2 0",
    );
}

/// Clean-room answers 475 Q2 and 477 Q3b: each level sets its own parentKey and then its own
/// parentArray, and a later region takes a key from an earlier one.
#[test]
fn layer_region_sets_the_parent_links_of_all_template_levels() {
    let t = load_test_xml(
        "region-parent-links",
        r##"
        <Ui xmlns="http://www.blizzard.com/wow/ui/">
            <Texture name="LinkBase" virtual="true" parentKey="Base" parentArray="Bases"/>
            <Texture name="LinkMiddle" virtual="true" inherits="LinkBase" parentKey="Middle"/>
            <Frame name="LinkTemplate" virtual="true">
                <Layers><Layer level="ARTWORK">
                    <Texture inherits="LinkMiddle" parentKey="First" parentArray="Owns"/>
                    <MaskTexture inherits="LinkMiddle" parentKey="Mask"/>
                    <Line inherits="LinkMiddle" parentKey="Line"/>
                </Layer></Layers>
            </Frame>
            <Frame name="LinkHost" parent="UIParent" inherits="LinkTemplate"/>
            <Button name="LinkButton" parent="UIParent">
                <NormalTexture inherits="LinkMiddle" parentKey="Own"/>
            </Button>
        </Ui>
        "##,
    );
    t.assert_lua_str(
        r#"
        local function describe(host)
            local bases = host.Bases
            return table.concat({
                #bases, tostring(bases[1] == host.First), tostring(bases[2] == host.Mask),
                tostring(bases[3] == host.Line), tostring(host.Base == host.Line),
                tostring(host.Middle == host.Line), tostring(host.First ~= host.Line),
                #host.Owns, tostring(host.Owns[1] == host.First),
            }, " ")
        end
        local loaded = describe(LinkHost)
        local made = describe(CreateFrame("Frame", nil, UIParent, "LinkTemplate"))
        local normal = LinkButton:GetNormalTexture()
        local slot = LinkButton.Base == normal and LinkButton.Middle == normal
            and LinkButton.Own == normal
        return (loaded == made and loaded or loaded .. " | " .. made) .. " " .. tostring(slot)
        "#,
        "3 true true true true true true 1 true true",
    );
}

const FONT_STRING_CHAIN_XML: &str = r##"
<Ui xmlns="http://www.blizzard.com/wow/ui/">
    <Script>
        FontChainLoads = {}
        FontChainBaseMixin = { FromBase = function() end }
        FontChainMiddleMixin = {}
        function FontChainMiddleMixin:OnMiddleLoad()
            table.insert(FontChainLoads, self.baseValue .. self.middleValue)
        end
    </Script>
    <Font name="FontChainFirst" virtual="true" font="Fonts\FRIZQT__.TTF" justifyH="RIGHT">
        <FontHeight val="17"/>
    </Font>
    <Font name="FontChainSecond" virtual="true" font="Fonts\FRIZQT__.TTF" justifyH="LEFT">
        <FontHeight val="23"/>
    </Font>
    <FontString name="FontChainBase" virtual="true" mixin="FontChainBaseMixin" text="base text"
        hidden="true" alpha="0.5" parentKey="Base" parentArray="Bases">
        <Size x="70" y="12"/>
        <KeyValues><KeyValue key="baseValue" value="b"/></KeyValues>
        <Scripts><OnLoad>table.insert(FontChainLoads, "base")</OnLoad></Scripts>
    </FontString>
    <FontString name="FontChainMiddle" virtual="true" mixin="FontChainMiddleMixin"
        inherits="FontChainFirst, FontChainBase">
        <Size x="80"/>
        <KeyValues><KeyValue key="middleValue" value="m"/></KeyValues>
        <Scripts><OnLoad method="OnMiddleLoad" inherit="prepend"/></Scripts>
    </FontString>
    <Frame name="FontChainTemplate" virtual="true">
        <Layers><Layer level="ARTWORK">
            <FontString parentKey="Kept" parentArray="Owns" inherits="FontChainMiddle"/>
            <FontString parentKey="Own" inherits="FontChainMiddle" text="own" hidden="false" alpha="1"/>
            <FontString parentKey="Fonts" inherits="FontChainFirst, FontChainSecond" text="x"/>
        </Layer></Layers>
    </Frame>
    <Frame name="FontChainHost" parent="UIParent" inherits="FontChainTemplate"/>
</Ui>
"##;

/// Clean-room answer 477, Q2: all template nodes of a FontString apply, bases first, and only the
/// first Font object of a list counts.
#[test]
fn font_string_applies_all_template_levels() {
    let t = load_test_xml("font-string-template-chain", FONT_STRING_CHAIN_XML);
    t.assert_lua_str(
        r#"
        local function describe(host)
            local kept, own, fonts = host.Kept, host.Own, host.Fonts
            local loads = table.concat(FontChainLoads, ",")
            FontChainLoads = {}
            return table.concat({
                kept:GetText(), tostring(kept:IsShown()), kept:GetAlpha(), kept:GetWidth(),
                kept:GetHeight(), kept:GetPoint(1), tostring(kept.FromBase ~= nil),
                own:GetText(), tostring(own:IsShown()), own:GetAlpha(),
                tostring(host.Base == own), #host.Bases, #host.Owns,
                select(2, fonts:GetFont()), fonts:GetPoint(1), loads,
            }, " ")
        end
        local loaded = describe(FontChainHost)
        local made = describe(CreateFrame("Frame", nil, UIParent, "FontChainTemplate"))
        return loaded == made and loaded or loaded .. " | " .. made
        "#,
        "base text false 0.5 80 12 RIGHT true own true 1 true 2 1 17 RIGHT base,bm,base,bm",
    );
}

/// Clean-room answer 477, Q3: a factory loads the content of every template level inside the call,
/// as the XML does.
#[test]
fn texture_factories_apply_all_template_levels() {
    let t = load_test_xml("texture-factory-template-chain", TEXTURE_CHAIN_XML);
    t.assert_lua_str(
        r#"
        local results = {}
        for _, method in ipairs({ "CreateTexture", "CreateMaskTexture", "CreateLine" }) do
            local host = CreateFrame("Frame", nil, UIParent)
            local region = host[method](host, nil, "ARTWORK", "TextureChainMiddle")
            table.insert(results, table.concat({
                region:GetScale(), region.Answer(), region.fromBase, region.loaded,
                type(region.Pulse), tostring(host.Glow == region),
            }, " "))
            if method ~= "CreateLine" then
                local point, target, _, x = region:GetPoint(1)
                table.insert(results, table.concat({
                    region:GetNumPoints(), point, tostring(target == host), x,
                    region:GetWidth(), region:GetHeight(),
                }, " "))
            end
        end
        return table.concat(results, "|")
        "#,
        "0.5 mixed kept loaded table true|1 LEFT true 4 40 20\
         |0.5 mixed kept loaded table true|1 LEFT true 4 40 20\
         |0.5 mixed kept loaded table true",
    );
}

/// Clean-room answer 477, Q3: `OnLoad` runs inside `CreateFontString`. A list is no template name.
#[test]
fn create_font_string_applies_all_template_levels() {
    let t = load_test_xml("font-string-factory-template-chain", FONT_STRING_CHAIN_XML);
    t.assert_lua_str(
        r#"
        FontChainLoads = {}
        local host = CreateFrame("Frame", nil, UIParent)
        local text = host:CreateFontString(nil, "ARTWORK", "FontChainMiddle")
        local loads = table.concat(FontChainLoads, ",")
        local listed = pcall(host.CreateFontString, host, nil, "ARTWORK",
            "FontChainMiddle, FontChainBase")
        host:CreateFontString(nil, "ARTWORK", "FontChainFirst")
        return table.concat({
            text:GetText(), tostring(text:IsShown()), text:GetAlpha(), text:GetWidth(),
            text:GetHeight(), text:GetPoint(1), tostring(text.FromBase ~= nil),
            tostring(host.Base == text), #host.Bases, loads, tostring(listed), #FontChainLoads,
        }, " ")
        "#,
        "base text false 0.5 80 12 RIGHT true true 1 base,bm false 2",
    );
}

const REGION_SHOW_XML: &str = r##"
<Ui xmlns="http://www.blizzard.com/wow/ui/">
    <Script>
        RegionShowLog = {}
        function RegionShowNote(name) table.insert(RegionShowLog, name) end
    </Script>
    <Texture name="RegionShowTexture" virtual="true">
        <Scripts>
            <OnLoad>RegionShowNote("load")</OnLoad>
            <OnShow>RegionShowNote("show")</OnShow>
        </Scripts>
    </Texture>
    <Texture name="RegionShowOnly" virtual="true">
        <Scripts><OnShow>RegionShowNote("only")</OnShow></Scripts>
    </Texture>
    <Texture name="RegionShowHidden" virtual="true" inherits="RegionShowTexture" hidden="true"/>
    <FontString name="RegionShowText" virtual="true">
        <Scripts>
            <OnLoad>RegionShowNote("textload")</OnLoad>
            <OnShow>RegionShowNote("textshow")</OnShow>
        </Scripts>
    </FontString>
    <Frame name="RegionShowHost" parent="UIParent">
        <Layers><Layer level="ARTWORK">
            <Texture inherits="RegionShowTexture"/>
            <Texture inherits="RegionShowOnly"/>
            <Texture inherits="RegionShowHidden"/>
            <FontString inherits="RegionShowText"/>
        </Layer></Layers>
        <Scripts><OnLoad>RegionShowNote("host")</OnLoad></Scripts>
    </Frame>
    <Script>RegionShowNote("next")</Script>
    <Frame name="RegionShowHiddenHost" parent="UIParent" hidden="true">
        <Layers><Layer level="ARTWORK"><Texture inherits="RegionShowTexture"/></Layer></Layers>
    </Frame>
</Ui>
"##;

/// Clean-room answer 477, Q3: the load of a region ends with its `OnLoad`, then its `OnShow` if it
/// is visible.
#[test]
fn a_visible_region_runs_on_show_after_its_on_load() {
    let t = load_test_xml("region-on-show-at-load", REGION_SHOW_XML);
    t.assert_lua_str(
        r#"
        local xml = table.concat(RegionShowLog, " ")
        RegionShowLog = {}
        RegionShowHiddenHost:Show()
        local later = table.concat(RegionShowLog, " ")
        return xml .. "|" .. later
        "#,
        "load show only load textload textshow host next load|show",
    );
    t.assert_lua_str(
        r#"
        RegionShowLog = {}
        local host = CreateFrame("Frame", nil, UIParent)
        for _, name in ipairs({ "RegionShowTexture", "RegionShowOnly", "RegionShowHidden" }) do
            host:CreateTexture(nil, "ARTWORK", name)
            RegionShowNote("/")
        end
        host:CreateFontString(nil, "ARTWORK", "RegionShowText")
        host:Hide()
        RegionShowNote("/")
        host:CreateTexture(nil, "ARTWORK", "RegionShowTexture")
        return table.concat(RegionShowLog, " ")
        "#,
        "load show / only / load / textload textshow / load",
    );
}

const REGION_SHOW_COUNT_XML: &str = r##"
<Ui xmlns="http://www.blizzard.com/wow/ui/">
    <Script>
        RegionShows = {}
        function CountRegionShow(region) RegionShows[region] = (RegionShows[region] or 0) + 1 end
        function RegionShowCounts(frame)
            return (RegionShows[frame.Mark] or 0) .. (RegionShows[frame.Child.Mark] or 0)
        end
    </Script>
    <Texture name="ShowCountMark" virtual="true" parentKey="Mark">
        <Scripts><OnShow>CountRegionShow(self)</OnShow></Scripts>
    </Texture>
    <Frame name="ShowCountTemplate" virtual="true">
        <Layers><Layer level="ARTWORK"><Texture inherits="ShowCountMark"/></Layer></Layers>
        <Frames><Frame parentKey="Child">
            <Layers><Layer level="ARTWORK"><Texture inherits="ShowCountMark"/></Layer></Layers>
        </Frame></Frames>
    </Frame>
    <Frame name="ShowCountHidden" virtual="true" hidden="true">
        <Layers><Layer level="ARTWORK"><Texture inherits="ShowCountMark"/></Layer></Layers>
        <Frames><Frame parentKey="Child">
            <Layers><Layer level="ARTWORK"><Texture inherits="ShowCountMark"/></Layer></Layers>
        </Frame></Frames>
    </Frame>
    <Frame name="ShowCountShown" virtual="true" hidden="false"/>
    <Frame name="XmlShowOwn" parent="UIParent">
        <Layers><Layer level="ARTWORK"><Texture inherits="ShowCountMark"/></Layer></Layers>
        <Frames><Frame parentKey="Child">
            <Layers><Layer level="ARTWORK"><Texture inherits="ShowCountMark"/></Layer></Layers>
        </Frame></Frames>
    </Frame>
    <Frame name="XmlShowVisible" parent="UIParent" inherits="ShowCountTemplate"/>
    <Frame name="XmlShowHidden" parent="UIParent" inherits="ShowCountHidden"/>
    <Frame name="XmlShowLate" parent="UIParent" inherits="ShowCountHidden" hidden="false"/>
    <Script>
        CreateFrame("Frame", "LuaShowVisible", UIParent, "ShowCountTemplate")
        CreateFrame("Frame", "LuaShowHidden", UIParent, "ShowCountHidden")
        CreateFrame("Frame", "LuaShowLate", UIParent, "ShowCountHidden, ShowCountShown")
    </Script>
</Ui>
"##;

/// The first show of a new frame must not reach a region that got its `OnShow` at its load. Each
/// pair counts a region of the frame and one of its child frame.
#[test]
fn a_region_of_a_new_frame_gets_on_show_once() {
    let t = load_test_xml("region-on-show-count", REGION_SHOW_COUNT_XML);
    t.assert_lua_str(
        r#"
        local results = {}
        for _, frame in ipairs({
            XmlShowOwn, XmlShowVisible, LuaShowVisible, XmlShowLate, LuaShowLate,
            XmlShowHidden, LuaShowHidden,
        }) do
            table.insert(results, RegionShowCounts(frame))
        end
        XmlShowHidden:Show()
        LuaShowHidden:Show()
        table.insert(results, RegionShowCounts(XmlShowHidden))
        table.insert(results, RegionShowCounts(LuaShowHidden))
        return table.concat(results, " ")
        "#,
        "11 11 11 11 11 00 00 11 11",
    );
}

/// Clean-room answer 477, Q3: the key values of all levels come directly after the mixins, before
/// the attributes. The mixin replaces a setter to see them.
#[test]
fn region_key_values_come_before_the_attributes() {
    let t = load_test_xml(
        "region-key-value-order",
        r##"
        <Ui xmlns="http://www.blizzard.com/wow/ui/">
            <Script>
                KeyOrderMixin = {}
                function KeyOrderMixin:SetAlpha()
                    self.seen = tostring(self.base) .. tostring(self.own)
                end
            </Script>
            <Texture name="KeyOrderTextureBase" virtual="true">
                <KeyValues><KeyValue key="base" value="b"/></KeyValues>
            </Texture>
            <Texture name="KeyOrderTexture" virtual="true" inherits="KeyOrderTextureBase"
                mixin="KeyOrderMixin" alpha="0.5">
                <KeyValues><KeyValue key="own" value="o"/></KeyValues>
            </Texture>
            <FontString name="KeyOrderTextBase" virtual="true">
                <KeyValues><KeyValue key="base" value="b"/></KeyValues>
            </FontString>
            <FontString name="KeyOrderText" virtual="true" inherits="KeyOrderTextBase"
                mixin="KeyOrderMixin" alpha="0.5">
                <KeyValues><KeyValue key="own" value="o"/></KeyValues>
            </FontString>
            <Frame name="KeyOrderHost" parent="UIParent">
                <Layers><Layer level="ARTWORK">
                    <Texture parentKey="Texture" inherits="KeyOrderTexture"/>
                    <FontString parentKey="Text" inherits="KeyOrderText"/>
                </Layer></Layers>
            </Frame>
        </Ui>
        "##,
    );
    t.assert_lua_str(
        r#"
        local host = KeyOrderHost
        local texture = host:CreateTexture(nil, "ARTWORK", "KeyOrderTexture")
        local text = host:CreateFontString(nil, "ARTWORK", "KeyOrderText")
        return table.concat({ host.Texture.seen, host.Text.seen, texture.seen, text.seen }, " ")
        "#,
        "bo bo bo bo",
    );
}

#[test]
fn texture_keeps_its_own_gradient_with_a_template() {
    let _t = load_test_xml("texture-template-gradient", TEXTURE_CHAIN_XML);
    let resolved = crate::xml::resolve_texture_inheritance(&crate::xml::TextureXml {
        inherits: Some("TextureChainMiddle".to_string()),
        gradient: Some(crate::xml::GradientXml {
            orientation: Some("HORIZONTAL".to_string()),
            min_color: None,
            max_color: None,
        }),
        ..Default::default()
    });
    let orientation = resolved.gradient.and_then(|gradient| gradient.orientation);
    assert_eq!(orientation.as_deref(), Some("HORIZONTAL"));
}

#[test]
fn adding_a_frame_keeps_every_array_entry_from_earlier_levels() {
    let t = load_test_xml(
        "mixed-array-per-level",
        r#"<Ui xmlns="http://www.blizzard.com/wow/ui/">
            <Texture name="ListTexture" virtual="true" parentArray="List"/>
            <Frame name="ListFrame" virtual="true" parentArray="List"/>
            <Frame name="ListHostTemplate" virtual="true">
                <Layers><Layer><Texture inherits="ListTexture" parentKey="Tex" parentArray="List"/></Layer></Layers>
                <Frames><Frame inherits="ListFrame" parentKey="Child" parentArray="List"/></Frames>
            </Frame>
            <Frame name="ListHost" parent="UIParent" inherits="ListHostTemplate">
                <Frames><Frame inherits="ListFrame" parentKey="Last" parentArray="List"/></Frames>
            </Frame>
        </Ui>"#,
    );
    t.env
        .exec(
            r#"
        local made = CreateFrame("Frame", nil, UIParent, "ListHostTemplate")
        for _, host in ipairs({ListHost, made}) do
            local list = host.List
            assert(list[1] == host.Tex and list[2] == host.Tex)
            assert(list[3] == host.Child and list[4] == host.Child)
        end
        assert(#made.List == 4 and #ListHost.List == 6)
        assert(ListHost.List[5] == ListHost.Last and ListHost.List[6] == ListHost.Last)
    "#,
        )
        .unwrap();
}

/// Clean-room answer 698: each name without a table gives one warning on each object, and the
/// other mixins are still copied.
#[test]
fn a_mixin_name_without_a_table_gives_a_warning() {
    let t = load_test_xml(
        "bad-mixin",
        r##"
        <Ui xmlns="http://www.blizzard.com/wow/ui/">
            <Script>BadMixinNumber = 7; BadMixinEmpty = {}; BadMixinGood = { Good = true }</Script>
            <Frame name="BadMixinTemplate" virtual="true" mixin="BadMixinMissing, BadMixinGood">
                <Layers><Layer level="ARTWORK">
                    <Texture parentKey="Tex" mixin="BadMixinMissing, BadMixinGood"/>
                    <FontString parentKey="Text" mixin="BadMixinMissing"/>
                </Layer></Layers>
                <Animations>
                    <AnimationGroup parentKey="Group" mixin="BadMixinMissing">
                        <Alpha parentKey="Fade" mixin="BadMixinGood"/>
                    </AnimationGroup>
                </Animations>
            </Frame>
            <Frame name="BadMixinXml" parent="UIParent" inherits="BadMixinTemplate"
                mixin="BadMixinNumber, BadMixinEmpty"/>
        </Ui>
        "##,
    );
    let warnings = || -> Vec<String> {
        let sim = t.env.state();
        let mut sim = sim.borrow_mut();
        let mut texts = std::mem::take(&mut sim.pending_warnings);
        texts.retain(|text| text.contains("bad mixin"));
        texts.into_iter().collect()
    };
    let regions = ["Texture", "FontString", "AnimationGroup"]
        .map(|object| format!("{object}: Has bad mixin: BadMixinMissing"));
    let expect = |found: Vec<String>, own: &[&str]| {
        let mut expected: Vec<String> = own.iter().map(|text| text.to_string()).collect();
        expected.extend(regions.clone());
        let (mut found, mut expected) = (found, expected);
        found.sort();
        expected.sort();
        assert_eq!(found, expected);
    };
    expect(
        warnings(),
        &[
            "BadMixinXml: Has bad mixin: BadMixinMissing",
            "BadMixinXml: Has bad mixin: BadMixinNumber",
        ],
    );
    t.env
        .exec("BadMixinLua = CreateFrame('Frame', nil, UIParent, 'BadMixinTemplate')")
        .unwrap();
    expect(warnings(), &["Frame: Has bad mixin: BadMixinMissing"]);
    t.assert_lua_true(
        "BadMixinXml.Good and BadMixinXml.Tex.Good and BadMixinXml.Group.Fade.Good \
         and BadMixinLua.Good and BadMixinLua.Tex.Good",
        "the good mixins are copied",
    );
}
