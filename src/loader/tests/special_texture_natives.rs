use super::*;

const SPECIAL_TEXTURE_FRAMES: &str = r#"
    <Script>
        PublicCalls = {}
        TrapMixin = {}
        for _, slot in ipairs({
            "NormalTexture", "PushedTexture", "HighlightTexture", "DisabledTexture",
            "CheckedTexture", "DisabledCheckedTexture", "StatusBarTexture", "ThumbTexture",
            "ColorWheelTexture", "ColorWheelThumbTexture", "ColorValueTexture",
            "ColorValueThumbTexture", "ColorAlphaTexture", "ColorAlphaThumbTexture",
        }) do
            for _, access in ipairs({"Get", "Set"}) do
                TrapMixin[access .. slot] = function() PublicCalls[access .. slot] = true end
            end
        end
        OwnedByAddOn = {}
        FalseOwned = false
    </Script>
    <CheckButton name="TrapCheckTemplate" virtual="true" mixin="TrapMixin">
        <NormalTexture name="$parentNormal" file="Interface\Buttons\WHITE8X8"/>
        <PushedTexture parentKey="Pushed" file="Interface\Buttons\WHITE8X8"/>
        <HighlightTexture parentKey="Highlight" file="Interface\Buttons\WHITE8X8"/>
        <DisabledTexture parentKey="Disabled" file="Interface\Buttons\WHITE8X8"/>
        <CheckedTexture name="OwnedByAddOn" file="Interface\Buttons\WHITE8X8"/>
        <DisabledCheckedTexture name="FalseOwned" file="Interface\Buttons\WHITE8X8"/>
    </CheckButton>
    <StatusBar name="TrapBarTemplate" virtual="true" mixin="TrapMixin">
        <BarTexture name="$parentBar" parentKey="Bar" file="Interface\Buttons\WHITE8X8"/>
    </StatusBar>
    <Slider name="TrapSliderTemplate" virtual="true" mixin="TrapMixin">
        <ThumbTexture name="$parentThumb" file="Interface\Buttons\WHITE8X8"/>
    </Slider>
    <ColorSelect name="TrapColorTemplate" virtual="true" mixin="TrapMixin">
        <ColorWheelTexture name="$parentWheel"/>
        <ColorWheelThumbTexture parentKey="WheelThumb"/>
        <ColorValueTexture parentKey="Value"/>
        <ColorValueThumbTexture parentKey="ValueThumb"/>
        <ColorAlphaTexture parentKey="Alpha"/>
        <ColorAlphaThumbTexture parentKey="AlphaThumb"/>
    </ColorSelect>
    <CheckButton name="XmlCheck" parent="UIParent" inherits="TrapCheckTemplate"/>
    <StatusBar name="XmlBar" parent="UIParent" inherits="TrapBarTemplate"/>
    <Slider name="XmlSlider" parent="UIParent" inherits="TrapSliderTemplate"/>
    <ColorSelect name="XmlColor" parent="UIParent" inherits="TrapColorTemplate"/>
    <Script>
        CreateFrame("CheckButton", "LuaCheck", UIParent, "TrapCheckTemplate")
        CreateFrame("StatusBar", "LuaBar", UIParent, "TrapBarTemplate")
        CreateFrame("Slider", "LuaSlider", UIParent, "TrapSliderTemplate")
        CreateFrame("ColorSelect", "LuaColor", UIParent, "TrapColorTemplate")
    </Script>
"#;

/// Read a slot with the method of an untouched frame: the mixin replaced it on `frame`.
const NATIVE_GET: &str = r#"
    local function native(frame, slot)
        return CreateFrame(frame:GetObjectType())["Get" .. slot](frame)
    end
"#;

fn load_special_textures(suffix: &str) -> TestCtx {
    load_test_xml(suffix, &format!("<Ui>{SPECIAL_TEXTURE_FRAMES}</Ui>"))
}

#[test]
fn special_textures_do_not_call_replaced_public_methods() {
    let t = load_special_textures("test-special-texture-natives");
    t.assert_lua_str(
        r#"
        local names = {}
        for name in pairs(PublicCalls) do names[#names + 1] = name end
        table.sort(names)
        return table.concat(names, ",")
        "#,
        "",
    );
    let missing: String = t
        .env
        .eval(&format!(
            r#"{NATIVE_GET}
            local missing = {{}}
            local slots = {{
                Check = {{"NormalTexture", "PushedTexture", "HighlightTexture",
                    "DisabledTexture", "CheckedTexture", "DisabledCheckedTexture"}},
                Bar = {{"StatusBarTexture"}},
                Slider = {{"ThumbTexture"}},
                Color = {{"ColorWheelTexture", "ColorWheelThumbTexture", "ColorValueTexture",
                    "ColorValueThumbTexture", "ColorAlphaTexture", "ColorAlphaThumbTexture"}},
            }}
            for _, origin in ipairs({{"Xml", "Lua"}}) do
                for kind, names in pairs(slots) do
                    local frame = _G[origin .. kind]
                    for _, slot in ipairs(names) do
                        local texture = native(frame, slot)
                        if not texture or texture:GetParent() ~= frame then
                            missing[#missing + 1] = origin .. kind .. "." .. slot
                        end
                    end
                end
            end
            table.sort(missing)
            return table.concat(missing, ",")
            "#
        ))
        .unwrap();
    assert_eq!(missing, "", "every declared texture must be bound");
    t.assert_lua_true(
        "rawget(_G, '__args') == nil and issecurevariable(XmlSlider, 'ThumbTexture') \
         and issecurevariable(XmlBar, 'Bar') and issecurevariable('XmlSliderThumb')",
        "generated chunk arguments stay local and Blizzard-loaded fields stay secure",
    );
}

#[test]
fn special_texture_names_publish_only_over_nil() {
    let t = load_special_textures("test-special-texture-names");
    for origin in ["Xml", "Lua"] {
        for (frame, slot, suffix) in [
            ("Check", "NormalTexture", "Normal"),
            ("Bar", "StatusBarTexture", "Bar"),
            ("Slider", "ThumbTexture", "Thumb"),
            ("Color", "ColorWheelTexture", "Wheel"),
        ] {
            let published: bool = t
                .env
                .eval(&format!(
                    "{NATIVE_GET} local texture = native({origin}{frame}, '{slot}') \
                     return texture ~= nil and {origin}{frame}{suffix} == texture"
                ))
                .unwrap();
            assert!(published, "{origin}{frame}{suffix} must name its {slot}");
        }
    }
    t.assert_lua_true(
        "type(OwnedByAddOn) == 'table' and OwnedByAddOn.GetObjectType == nil",
        "CheckedTexture must not replace an existing table",
    );
    t.assert_lua_true(
        "FalseOwned == false",
        "DisabledCheckedTexture must not replace an existing false",
    );
}

#[test]
fn an_inherited_bar_texture_is_made_once() {
    let t = load_test_xml(
        "test-inherited-bar-texture-once",
        r#"<Ui>
        <StatusBar name="OnceBarTemplate" virtual="true">
            <BarTexture parentKey="Bar" file="Interface\Buttons\WHITE8X8"/>
            <BarColor r="1" g="0" b="0"/>
        </StatusBar>
        <StatusBar name="OnceXmlBar" parent="UIParent" inherits="OnceBarTemplate"/>
        <Script>CreateFrame("StatusBar", "OnceLuaBar", UIParent, "OnceBarTemplate")</Script>
        </Ui>"#,
    );
    for bar in ["OnceXmlBar", "OnceLuaBar"] {
        t.assert_lua_true(
            &format!("select('#', {bar}:GetRegions()) == 1"),
            "one element makes one texture",
        );
        t.assert_lua_true(
            &format!("{bar}.Bar == {bar}:GetStatusBarTexture()"),
            "the key is the texture that the bar fills",
        );
        t.assert_lua_true(
            &format!("{bar}:GetStatusBarColor() == 1"),
            "the inherited colour stays",
        );
    }
}

/// Clean-room answer 449, part 6.
#[test]
fn each_bar_texture_element_makes_its_own_texture() {
    let t = load_test_xml(
        "test-two-bar-textures",
        r#"<Ui>
        <StatusBar name="TwoBarTemplate" virtual="true" drawLayer="BORDER">
            <BarTexture parentKey="First" file="Interface\Buttons\WHITE8X8"/>
        </StatusBar>
        <StatusBar name="TwoBar" parent="UIParent" inherits="TwoBarTemplate">
            <BarTexture hidden="true" file="Interface\Buttons\WHITE8X8"/>
        </StatusBar>
        <StatusBar name="SameKeyBar" parent="UIParent" inherits="TwoBarTemplate" drawLayer="BACKGROUND">
            <BarTexture parentKey="First" file="Interface\Buttons\WHITE8X8"/>
        </StatusBar>
        <StatusBar name="InheritedFillBar" parent="UIParent" inherits="TwoBarTemplate" drawLayer="BACKGROUND"/>
        </Ui>"#,
    );
    for bar in ["TwoBar", "SameKeyBar"] {
        t.assert_lua_true(
            &format!("select('#', {bar}:GetRegions()) == 2 and {bar}.Bar == nil"),
            "two elements make two textures, and only the XML names a key",
        );
        t.assert_lua_true(
            &format!("{bar}:GetStatusBarTexture():IsShown()"),
            "the fill is shown",
        );
    }
    t.assert_lua_true(
        "TwoBar.First ~= TwoBar:GetStatusBarTexture() and not TwoBar.First:IsShown() \
         and TwoBar.First:GetParent() == TwoBar and TwoBar.First:GetNumPoints() > 0",
        "the key stays on the hidden texture of the template",
    );
    t.assert_lua_true(
        "SameKeyBar.First == SameKeyBar:GetStatusBarTexture()",
        "the same key names the second texture",
    );
    t.assert_lua_true(
        "TwoBar:GetStatusBarTexture():GetDrawLayer() == 'ARTWORK' \
         and SameKeyBar:GetStatusBarTexture():GetDrawLayer() == 'BACKGROUND' \
         and InheritedFillBar:GetStatusBarTexture():GetDrawLayer() == 'BORDER'",
        "the fill takes the layer of the element that holds its <BarTexture>",
    );
}

const CHANGED_BY_CHILD_FRAMES: &str = r#"
    <Script>
        CHANGED = "Interface\\Buttons\\UI-Panel-Button-Up"
        function ChangeSlot(child, slot)
            local owner = child:GetParent()
            owner["Get" .. slot](owner):SetTexture(CHANGED)
        end
    </Script>
    <Button name="ChangedButtonTemplate" virtual="true">
        <NormalTexture file="Interface\Buttons\WHITE8X8"/>
    </Button>
    <Slider name="ChangedSliderTemplate" virtual="true">
        <ThumbTexture file="Interface\Buttons\WHITE8X8"/>
    </Slider>
    <ColorSelect name="ChangedColorTemplate" virtual="true">
        <ColorWheelThumbTexture file="Interface\Buttons\WHITE8X8"/>
    </ColorSelect>
    <Cooldown name="ChangedCooldownTemplate" virtual="true" drawEdge="true"/>
    <Button name="ChangedButton" parent="UIParent" inherits="ChangedButtonTemplate">
        <Frames><Frame><Scripts><OnLoad>ChangeSlot(self, "NormalTexture")</OnLoad></Scripts></Frame></Frames>
    </Button>
    <Slider name="ChangedSlider" parent="UIParent" inherits="ChangedSliderTemplate">
        <Frames><Frame><Scripts><OnLoad>ChangeSlot(self, "ThumbTexture")</OnLoad></Scripts></Frame></Frames>
    </Slider>
    <ColorSelect name="ChangedColor" parent="UIParent" inherits="ChangedColorTemplate">
        <Frames><Frame><Scripts><OnLoad>ChangeSlot(self, "ColorWheelThumbTexture")</OnLoad></Scripts></Frame></Frames>
    </ColorSelect>
    <Cooldown name="ChangedCooldown" parent="UIParent" inherits="ChangedCooldownTemplate">
        <Frames><Frame><Scripts><OnLoad>self:GetParent():SetDrawEdge(false)</OnLoad></Scripts></Frame></Frames>
    </Cooldown>
    <Cooldown name="PlainCooldown" parent="UIParent" inherits="ChangedCooldownTemplate"/>
"#;

/// The children of the frame load after its templates and before its own extras.
#[test]
fn a_child_on_load_changes_inherited_parts_for_good() {
    let t = load_test_xml(
        "changed-inherited-parts",
        &format!("<Ui>{CHANGED_BY_CHILD_FRAMES}</Ui>"),
    );
    t.env
        .exec(
            r#"
        local probe = UIParent:CreateTexture()
        probe:SetTexture(CHANGED)
        local changed = probe:GetTexture()
        assert(ChangedButton:GetNormalTexture():GetTexture() == changed, "button")
        assert(ChangedSlider:GetThumbTexture():GetTexture() == changed, "slider")
        assert(ChangedColor:GetColorWheelThumbTexture():GetTexture() == changed, "color select")
        assert(PlainCooldown:GetDrawEdge() == true, "template value")
        assert(ChangedCooldown:GetDrawEdge() == false, "cooldown")
    "#,
        )
        .unwrap();
}

/// Clean-room answer 449, part 7C.
#[test]
fn each_thumb_and_state_texture_element_makes_its_own_texture() {
    let t = load_test_xml(
        "test-two-slot-textures",
        r#"<Ui>
        <Slider name="TwoThumbTemplate" virtual="true" drawLayer="BORDER">
            <ThumbTexture parentKey="First" file="Interface\Buttons\WHITE8X8"/>
        </Slider>
        <Button name="TwoNormalTemplate" virtual="true">
            <NormalTexture parentKey="First" file="Interface\Buttons\WHITE8X8"/>
        </Button>
        <Slider name="TwoThumbs" parent="UIParent" inherits="TwoThumbTemplate">
            <ThumbTexture drawLayer="ARTWORK" file="Interface\Buttons\UI-Panel-Button-Up">
                <Anchors><Anchor point="LEFT"/></Anchors>
            </ThumbTexture>
        </Slider>
        <Button name="TwoNormals" parent="UIParent" inherits="TwoNormalTemplate">
            <NormalTexture file="Interface\Buttons\UI-Panel-Button-Up">
                <Anchors><Anchor point="LEFT"/></Anchors>
            </NormalTexture>
        </Button>
        <Slider name="WrittenKeyTemplate" virtual="true">
            <ThumbTexture parentKey="ThumbTexture" file="Interface\Buttons\WHITE8X8"/>
        </Slider>
        <Slider name="WrittenKey" parent="UIParent" inherits="WrittenKeyTemplate">
            <ThumbTexture file="Interface\Buttons\UI-Panel-Button-Up"/>
        </Slider>
        <Frame name="SlotHolderTemplate" virtual="true"><Frames>
            <Button parentKey="Inner" inherits="TwoNormalTemplate">
                <NormalTexture file="Interface\Buttons\UI-Panel-Button-Up"/>
            </Button>
        </Frames></Frame>
        <Script>
            CreateFrame("Slider", "OneThumb", UIParent, "TwoThumbTemplate")
            CreateFrame("Button", "OneNormal", UIParent, "TwoNormalTemplate")
            TwoInner = CreateFrame("Frame", nil, UIParent, "SlotHolderTemplate").Inner
        </Script>
        </Ui>"#,
    );
    t.env
        .exec(
            r#"
        local function textures(frame)
            local count = 0
            for _, region in ipairs({frame:GetRegions()}) do
                count = count + (region:IsObjectType("Texture") and 1 or 0)
            end
            return count
        end
        for frame, slot in pairs({[TwoThumbs] = "Thumb", [TwoNormals] = "Normal", [TwoInner] = "Normal"}) do
            local texture = frame["Get" .. slot .. "Texture"](frame)
            assert(textures(frame) == 2, "two elements make two textures")
            assert(frame.First ~= texture and texture:IsShown())
            assert(not frame.First:IsShown() and frame.First:GetParent() == frame)
            assert(texture:GetTexture() ~= frame.First:GetTexture(), "each has its own image")
        end
        for frame, slot in pairs({[OneThumb] = "Thumb", [OneNormal] = "Normal"}) do
            assert(textures(frame) == 1 and frame.First:IsShown())
            assert(frame["Get" .. slot .. "Texture"](frame) == frame.First)
        end
        assert(TwoThumbs.First:GetParentKey() == "First", "written key of the old thumb")
        assert(TwoThumbs.ThumbTexture == nil, "no field without a written key")
        assert(TwoThumbs:GetThumbTexture():GetParentKey() == nil)
        local old = WrittenKey.ThumbTexture
        assert(old:GetParentKey() == "ThumbTexture" and not old:IsShown(), "it keeps this name too")
        assert(WrittenKey:GetThumbTexture() ~= old and WrittenKey:GetThumbTexture():IsShown())
        assert(TwoThumbs:GetThumbTexture():GetNumPoints() == 0, "the slider places the thumb")
        assert(OneThumb.First:GetDrawLayer() == "BORDER", "layer of the slider element")
        assert(TwoThumbs:GetThumbTexture():GetDrawLayer() == "OVERLAY", "its element names no layer")
        assert(TwoNormals:GetNormalTexture():GetPoint(1) == "LEFT", "the element keeps its points")
    "#,
        )
        .unwrap();
}

/// Clean-room answers 477 Q3 and 478 Q1: each level sets its key and appends once.
#[test]
fn slot_textures_set_the_parent_links_of_every_template_level() {
    let t = load_test_xml(
        "test-slot-texture-parent-links",
        r#"<Ui>
        <Texture name="SlotLinkBase" virtual="true" parentKey="Base" parentArray="Slots"/>
        <Texture name="SlotLinkArt" virtual="true" inherits="SlotLinkBase" parentKey="Art" parentArray="Slots"
            file="Interface\Buttons\WHITE8X8"/>
        <Button name="LinkButtonTemplate" virtual="true">
            <NormalTexture inherits="SlotLinkArt" parentKey="Own" parentArray="Slots"/>
        </Button>
        <StatusBar name="LinkBarTemplate" virtual="true">
            <BarTexture inherits="SlotLinkArt" parentKey="Own" parentArray="Slots"/>
        </StatusBar>
        <Slider name="LinkSliderTemplate" virtual="true">
            <ThumbTexture inherits="SlotLinkArt" parentKey="Own" parentArray="Slots"/>
        </Slider>
        <ColorSelect name="LinkColorTemplate" virtual="true">
            <ColorWheelTexture inherits="SlotLinkArt" parentKey="Own" parentArray="Slots"/>
        </ColorSelect>
        <Button name="XmlLinkButton" parent="UIParent" inherits="LinkButtonTemplate"/>
        <StatusBar name="XmlLinkBar" parent="UIParent" inherits="LinkBarTemplate"/>
        <Slider name="XmlLinkSlider" parent="UIParent" inherits="LinkSliderTemplate"/>
        <ColorSelect name="XmlLinkColor" parent="UIParent" inherits="LinkColorTemplate"/>
        <Button name="OwnLinkButton" parent="UIParent">
            <NormalTexture inherits="SlotLinkArt" parentKey="Own" parentArray="Slots"/>
        </Button>
        <StatusBar name="OwnLinkBar" parent="UIParent">
            <BarTexture inherits="SlotLinkArt" parentKey="Own" parentArray="Slots"/>
        </StatusBar>
        <Slider name="OwnLinkSlider" parent="UIParent">
            <ThumbTexture inherits="SlotLinkArt" parentKey="Own" parentArray="Slots"/>
        </Slider>
        <ColorSelect name="OwnLinkColor" parent="UIParent">
            <ColorWheelTexture inherits="SlotLinkArt" parentKey="Own" parentArray="Slots"/>
        </ColorSelect>
        <Script>
            CreateFrame("Button", "LuaLinkButton", UIParent, "LinkButtonTemplate")
            CreateFrame("StatusBar", "LuaLinkBar", UIParent, "LinkBarTemplate")
            CreateFrame("Slider", "LuaLinkSlider", UIParent, "LinkSliderTemplate")
            CreateFrame("ColorSelect", "LuaLinkColor", UIParent, "LinkColorTemplate")
        </Script>
        </Ui>"#,
    );
    for origin in ["Xml", "Own", "Lua"] {
        for (kind, getter) in [
            ("Button", "GetNormalTexture"),
            ("Bar", "GetStatusBarTexture"),
            ("Slider", "GetThumbTexture"),
            ("Color", "GetColorWheelTexture"),
        ] {
            let frame = format!("{origin}Link{kind}");
            t.assert_lua_str(
                &format!(
                    "return (function() local f, out = {frame}, {{}} local slot = f:{getter}() \
                     for _, key in ipairs({{'Base', 'Art', 'Own'}}) do out[#out + 1] = tostring(f[key] == slot) end \
                     for _, entry in ipairs(f.Slots) do out[#out + 1] = tostring(entry == slot) end \
                     return table.concat(out, ' ') end)()"
                ),
                "true true true true true true",
            );
        }
    }
}
