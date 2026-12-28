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
        <BarTexture name="$parentBar" file="Interface\Buttons\WHITE8X8"/>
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
            <BarTexture file="Interface\Buttons\WHITE8X8"/>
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
