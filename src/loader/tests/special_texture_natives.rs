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

/// Clean-room answer 449, 6.6 and 7C.2: a written key is a plain field. The stock pair is in
/// `CommonSquareIconButtonTemplate`, `UIWidgetBaseButtonTemplate` and `TieredEntranceTraitsContainer`.
#[test]
fn a_written_key_with_the_name_of_another_slot_leaves_the_slots() {
    const NORMAL: &str = r#"<NormalTexture file="Interface\Buttons\UI-Panel-Button-Up"/>"#;
    const DISABLED: &str =
        r#"<DisabledTexture parentKey="NormalTexture" file="Interface\Buttons\WHITE8X8"/>"#;
    const LAYER: &str = r#"<Layers><Layer level="OVERLAY">
        <Texture parentKey="NormalTexture" file="Interface\Buttons\WHITE8X8"/></Layer></Layers>"#;
    let xml = [
        ("NormalFirst", format!("{NORMAL}{DISABLED}")),
        ("DisabledFirst", format!("{DISABLED}{NORMAL}")),
        ("LayerKey", format!("{LAYER}{NORMAL}")),
    ]
    .map(|(name, elements)| {
        format!(
            r#"<Button name="{name}Template" virtual="true">{elements}</Button>
            <Button name="{name}" parent="UIParent">{elements}</Button>"#
        )
    })
    .concat();
    let t = load_test_xml("test-written-slot-key", &format!("<Ui>{xml}</Ui>"));
    t.env
        .exec(
            r#"
        local function check(button, written)
            local normal, field = button:GetNormalTexture(), button.NormalTexture
            assert(normal and field and normal ~= field, "the slot and the field are two objects")
            assert(normal:GetTexture() ~= field:GetTexture(), "each has its own image")
            assert(button:GetDisabledTexture() == written(button), "disabled slot")
            button:SetNormalTexture("Interface\\Buttons\\UI-Panel-Button-Down")
            assert(button:GetNormalTexture() == normal and button.NormalTexture == field)
            field:SetParentKey("NormalTexture")
            button.NormalTexture = nil
            assert(button:GetNormalTexture() == normal, "an empty field leaves the slot")
            button.NormalTexture = field
            assert(button:GetNormalTexture() == normal, "an assignment leaves the slot")
            field:ClearParentKey()
            assert(button:GetNormalTexture() == normal)
            assert(button:GetDisabledTexture() == written(button), "a cleared key leaves the slot")
        end
        local function make(name) return CreateFrame("Button", nil, UIParent, name .. "Template") end
        for _, name in ipairs({"NormalFirst", "DisabledFirst"}) do
            for _, button in ipairs({_G[name], make(name)}) do
                local field = button.NormalTexture
                check(button, function() return field end)
            end
        end
        for _, button in ipairs({LayerKey, make("LayerKey")}) do
            check(button, function() return nil end)
        end
    "#,
        )
        .unwrap();
}

/// A layer texture whose key names a slot that the button does not have stays a plain field: it is
/// no state texture, and a state of the button does not hide it.
#[test]
fn a_written_key_with_the_name_of_an_empty_slot_is_a_plain_field() {
    let layer = r#"<Layers><Layer level="OVERLAY">
        <Texture parentKey="NormalTexture" file="Interface\Buttons\WHITE8X8"/></Layer></Layers>"#;
    let t = load_test_xml(
        "test-written-empty-slot-key",
        &format!(
            r#"<Ui><Button name="EmptySlotTemplate" virtual="true">{layer}</Button>
            <Button name="EmptySlot" parent="UIParent">{layer}</Button></Ui>"#
        ),
    );
    t.env
        .exec(
            r#"
        for _, button in ipairs({EmptySlot, CreateFrame("Button", nil, UIParent, "EmptySlotTemplate")}) do
            local field = assert(button.NormalTexture)
            assert(button:GetNormalTexture() == nil, "the field is no state texture")
            button:Disable()
            assert(field:IsVisible() and field:GetDrawLayer() == "OVERLAY")
            button:SetNormalTexture("Interface\\Buttons\\UI-Panel-Button-Up")
            local slot = assert(button:GetNormalTexture())
            assert(slot ~= field and button.NormalTexture == field)
            assert(slot:GetTexture() ~= field:GetTexture(), "each has its own image")
        end
    "#,
        )
        .unwrap();
}

const STATE_SLOTS: [&str; 6] = [
    "Normal",
    "Pushed",
    "Disabled",
    "Highlight",
    "Checked",
    "DisabledChecked",
];

/// Three buttons whose six state textures inherit `Art`: `FromXml`, `MadeByLua`, and `Changed`,
/// whose own elements have the attributes `changed`.
fn load_state_texture_buttons(test: &str, art: &str, changed: &str) -> TestCtx {
    let elements = |attributes: &str| {
        STATE_SLOTS
            .map(|slot| format!(r#"<{slot}Texture inherits="Art" {attributes}/>"#))
            .concat()
    };
    let (inherited, own) = (elements(""), elements(changed));
    let xml = format!(
        r#"<Ui>
        <Texture name="Art" virtual="true" file="Interface\Buttons\WHITE8X8" {art}/>
        <CheckButton name="StatesTemplate" virtual="true">{inherited}<Layers><Layer>
            <Texture parentKey="Layer" inherits="Art"/>
            <Texture parentKey="ChangedLayer" inherits="Art" {changed}/>
        </Layer></Layers></CheckButton>
        <CheckButton name="FromXml" parent="UIParent" inherits="StatesTemplate"/>
        <CheckButton name="Changed" parent="UIParent" inherits="StatesTemplate">{own}</CheckButton>
        <Script>MadeByLua = CreateFrame("CheckButton", nil, UIParent, "StatesTemplate")</Script>
        </Ui>"#
    );
    load_test_xml(test, &xml)
}

/// Stock users: `UIWidgetBaseButtonTemplate` and the zoom buttons of the minimap.
#[test]
fn texture_elements_apply_desaturated() {
    let t = load_state_texture_buttons(
        "test-desaturated-textures",
        r#"desaturated="true""#,
        r#"desaturated="false""#,
    );
    t.env
        .exec(
            r#"
        for button, gray in pairs({[FromXml] = true, [MadeByLua] = true, [Changed] = false}) do
            for _, slot in ipairs({"Normal", "Pushed", "Disabled", "Highlight", "Checked", "DisabledChecked"}) do
                local texture = button["Get" .. slot .. "Texture"](button)
                assert(texture:IsDesaturated() == gray, slot)
            end
            assert(button.Layer:IsDesaturated() and not button.ChangedLayer:IsDesaturated())
        end
    "#,
        )
        .unwrap();
}

/// `rotation` is in degrees. Stock users: `Icon2Mask` of `Blizzard_TalentButtonSelect.xml`,
/// `behindCameraIcon` of the nameplates.
#[test]
fn texture_elements_apply_rotation() {
    let t = load_state_texture_buttons(
        "test-rotated-textures",
        r#"rotation="180""#,
        r#"rotation="45""#,
    );
    t.env
        .exec(
            r#"
        local function turned(texture, degrees, name)
            assert(math.abs(texture:GetRotation() - math.rad(degrees)) < 1e-5, name)
        end
        for button, degrees in pairs({[FromXml] = 180, [MadeByLua] = 180, [Changed] = 45}) do
            for _, slot in ipairs({"Normal", "Pushed", "Disabled", "Highlight", "Checked", "DisabledChecked"}) do
                turned(button["Get" .. slot .. "Texture"](button), degrees, slot)
            end
            turned(button.Layer, 180, "Layer")
            turned(button.ChangedLayer, 45, "ChangedLayer")
        end
    "#,
        )
        .unwrap();
}

#[test]
fn a_mask_element_applies_rotation() {
    let t = load_test_xml(
        "test-rotated-mask",
        r#"<Ui><Frame name="TurnedMaskOwner" parent="UIParent"><Layers><Layer>
            <Texture parentKey="Icon"/>
            <MaskTexture parentKey="IconMask" rotation="180">
                <MaskedTextures><MaskedTexture childKey="Icon"/></MaskedTextures>
            </MaskTexture>
        </Layer></Layers></Frame></Ui>"#,
    );
    t.env
        .exec("assert(math.abs(TurnedMaskOwner.IconMask:GetRotation() - math.pi) < 1e-5)")
        .unwrap();
}

/// Stock user: the highlight of `CommonSquareIconButtonTemplate`.
#[test]
fn state_texture_elements_apply_alpha() {
    let t =
        load_state_texture_buttons("test-state-texture-alpha", r#"alpha="0.5""#, r#"alpha="0""#);
    t.env
        .exec(
            r#"
        local plain = UIParent:CreateTexture()
        plain:SetAlpha(0.5)
        local half = plain:GetAlpha() -- a texture stores its alpha as one byte
        assert(half > 0 and half < 1)
        for button, alpha in pairs({[FromXml] = half, [MadeByLua] = half, [Changed] = 0}) do
            for _, slot in ipairs({"Normal", "Pushed", "Disabled", "Highlight", "Checked", "DisabledChecked"}) do
                local texture = button["Get" .. slot .. "Texture"](button)
                assert(texture:GetAlpha() == alpha, slot)
            end
        end
        local highlight = FromXml:GetHighlightTexture()
        FromXml:SetHighlightTexture("Interface\\Buttons\\UI-Panel-Button-Up")
        assert(FromXml:GetHighlightTexture() == highlight and highlight:GetAlpha() == half, "new file")
        if FromXml.SetHighlightAtlas then
            FromXml:SetHighlightAtlas("common-button-square-gray-up")
            assert(FromXml:GetHighlightTexture() == highlight and highlight:GetAlpha() == half, "new atlas")
        end
    "#,
        )
        .unwrap();
}

/// A layer texture with the key of a slot is no state texture, also when the slot is empty.
#[test]
fn a_layer_texture_with_the_key_of_an_empty_slot_is_a_plain_field() {
    const LAYER: &str = r#"<Layers><Layer level="ARTWORK">
        <Texture parentKey="NormalTexture"/><Texture parentKey="HighlightTexture"/>
        </Layer></Layers>"#;
    let xml = format!(
        r#"<Ui><Button name="EmptySlotTemplate" virtual="true">{LAYER}</Button>
        <Button name="EmptySlot" parent="UIParent">{LAYER}</Button></Ui>"#
    );
    let t = load_test_xml("test-empty-slot-key", &xml);
    t.env
        .exec(
            r#"
        for _, button in ipairs({EmptySlot, CreateFrame("Button", nil, UIParent, "EmptySlotTemplate")}) do
            local field = button.NormalTexture
            field:SetAtlas("search-highlight")
            assert(button:GetNormalTexture() == nil and button:GetHighlightTexture() == nil)
            button:SetNormalTexture("Interface\\Buttons\\UI-Panel-Button-Down")
            local slot = button:GetNormalTexture()
            assert(slot and slot ~= field and button.NormalTexture == field, "a new object")
            assert(field:GetAtlas() == "search-highlight", "the layer texture keeps its image")
            button:ClearNormalTexture()
            assert(field:GetAtlas() == "search-highlight")
        end
    "#,
        )
        .unwrap();
}
