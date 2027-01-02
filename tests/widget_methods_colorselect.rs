//! Tests for ColorSelect and StatusBar widget methods.

use wow_ui_sim::lua_api::WowLuaEnv;

#[cfg(feature = "retail-12-0-0")]
use crate::vertex_color_animation::vertex_color_expected::decode_table_lua;

#[cfg(feature = "retail-12-0-0")]
fn check_vertex_boolean_behavior(body: &str) {
    let env = WowLuaEnv::new().unwrap();
    env.exec(&decode_table_lua()).unwrap();
    env.exec(
        r#"
        local parent = CreateFrame("Frame")
        regions = {parent:CreateTexture(), parent:CreateFontString()}
        yes = { r = 0.125, g = 0.25, b = 0.5, a = 0.75 }
        no = { r = 0.875, g = 0.625, b = 0.375, a = 0.25 }
        function assertColor(region, color)
            local r, g, b, a = region:GetVertexColor()
            local function expected(channel)
                if region:IsObjectType("Texture") then
                    return DECODE[math.floor(channel * 255 + 0.5)]
                end
                return channel
            end
            assert(r == expected(color.r) and g == expected(color.g) and
                b == expected(color.b) and a == expected(color.a),
                "selected RGBA differs")
        end
        "#,
    )
    .unwrap();
    env.exec(body).unwrap();
}

#[test]
#[cfg(feature = "retail-12-0-0")]
fn vertex_boolean_selects_both_rgba_branches() {
    check_vertex_boolean_behavior(
        r#"
        for _, region in ipairs(regions) do
            region:SetVertexColorFromBoolean(true, yes, no)
            assertColor(region, yes)
            region:SetVertexColorFromBoolean(false, yes, no)
            assertColor(region, no)
        end
        "#,
    );
}

#[test]
#[cfg(feature = "retail-12-0-0")]
fn vertex_boolean_returns_zero_values() {
    check_vertex_boolean_behavior(
        r#"
        for _, region in ipairs(regions) do
            assert(select('#', region:SetVertexColorFromBoolean(true, yes, no)) == 0)
            assert(select('#', region:SetVertexColorFromBoolean(false, yes, no)) == 0)
        end
        "#,
    );
}

#[test]
#[cfg(feature = "retail-12-0-0")]
fn vertex_boolean_preserves_input_colors() {
    check_vertex_boolean_behavior(
        r#"
        for _, region in ipairs(regions) do
            for _, condition in ipairs({true, false}) do
                region:SetVertexColorFromBoolean(condition, yes, no)
                assert(yes.r == 0.125 and yes.g == 0.25 and yes.b == 0.5 and yes.a == 0.75)
                assert(no.r == 0.875 and no.g == 0.625 and no.b == 0.375 and no.a == 0.25)
            end
        end
        "#,
    );
}

#[test]
#[cfg(feature = "retail-12-0-0")]
fn vertex_boolean_isolates_region_instances() {
    check_vertex_boolean_behavior(
        r#"
        local parent = CreateFrame("Frame")
        local peers = {parent:CreateTexture(), parent:CreateFontString()}
        for index, region in ipairs(regions) do
            local peer = peers[index]
            peer:SetVertexColor(0.5, 0.25, 0.125, 1)
            region:SetVertexColorFromBoolean(true, yes, no)
            assertColor(peer, {r=0.5, g=0.25, b=0.125, a=1})
            peer:SetVertexColorFromBoolean(false, yes, no)
            assertColor(region, yes)
            assertColor(peer, no)
            region:SetVertexColorFromBoolean(false, yes, no)
            assertColor(peer, no)
        end
        "#,
    );
}

#[test]
#[cfg(feature = "retail-12-0-0")]
fn statusbar_fill_style_enum_numeric_values() {
    WowLuaEnv::new()
        .unwrap()
        .exec(
            r#"
            local styles = Enum.StatusBarFillStyle
            for name, expected in pairs({Standard = 0, StandardNoRangeFill = 1, Center = 2, Reverse = 3}) do
                assert(type(styles[name]) == "number", name .. " must be numeric")
                assert(styles[name] == expected, name .. " has wrong enum value")
            end
            "#,
        )
        .unwrap();
}

#[test]
#[cfg(feature = "retail-12-0-0")]
fn statusbar_fill_style_numeric_roundtrip_and_getter_arity() {
    let failures: String = WowLuaEnv::new()
        .unwrap()
        .eval(
            r#"
            local bar = CreateFrame("StatusBar")
            local failures = {}
            local function check(expected, ...)
                local actual = ...
                if select('#', ...) ~= 1 or type(actual) ~= "number" or actual ~= expected then
                    failures[#failures + 1] = string.format(
                        "style %d: expected one numeric return, got %d returns, %s %s",
                        expected, select('#', ...), type(actual), tostring(actual))
                end
            end
            for _, name in ipairs({"Standard", "StandardNoRangeFill", "Center", "Reverse"}) do
                local style = Enum.StatusBarFillStyle[name]
                bar:SetFillStyle(style)
                check(style, bar:GetFillStyle())
            end
            return table.concat(failures, "\n")
            "#,
        )
        .unwrap();
    assert_eq!(failures, "");
}

#[test]
#[cfg(feature = "retail-12-0-0")]
fn statusbar_fill_style_setter_returns_zero_values() {
    WowLuaEnv::new()
        .unwrap()
        .exec(
            r#"
            local bar = CreateFrame("StatusBar")
            for _, name in ipairs({"Standard", "StandardNoRangeFill", "Center", "Reverse"}) do
                assert(select('#', bar:SetFillStyle(Enum.StatusBarFillStyle[name])) == 0,
                    name .. " setter must return zero values")
            end
            "#,
        )
        .unwrap();
}

#[test]
#[cfg(feature = "retail-12-0-0")]
fn statusbar_fill_style_later_mutation_and_instance_isolation() {
    WowLuaEnv::new()
        .unwrap()
        .exec(
            r#"
            local first = CreateFrame("StatusBar")
            local second = CreateFrame("StatusBar")
            local styles = Enum.StatusBarFillStyle
            first:SetFillStyle(styles.Center)
            second:SetFillStyle(styles.Reverse)
            assert(first:GetFillStyle() == styles.Center, "first explicitly set style lost")
            assert(second:GetFillStyle() == styles.Reverse, "second explicitly set style lost")
            first:SetFillStyle(styles.StandardNoRangeFill)
            assert(first:GetFillStyle() == styles.StandardNoRangeFill, "first mutation lost")
            assert(second:GetFillStyle() == styles.Reverse, "first mutation changed second")
            second:SetFillStyle(styles.Standard)
            assert(second:GetFillStyle() == styles.Standard, "second mutation lost")
            assert(first:GetFillStyle() == styles.StandardNoRangeFill, "second mutation changed first")
            "#,
        )
        .unwrap();
}

#[test]
#[cfg(feature = "retail-12-0-0")]
fn statusbar_fill_style_strict_numeric_validation_simulator_policy() {
    let failures: String = WowLuaEnv::new()
        .unwrap()
        .eval(
            r#"
            local bar = CreateFrame("StatusBar")
            local failures = {}
            local cases = {
                {"nil", nil}, {"legacy string", "REVERSE"}, {"numeric string", "2"},
                {"boolean", true}, {"table", {}}, {"negative", -1}, {"above range", 4},
                {"fraction", 1.5}, {"NaN", 0/0}, {"infinity", math.huge},
            }
            for _, case in ipairs(cases) do
                bar:SetFillStyle(Enum.StatusBarFillStyle.Center)
                local accepted = pcall(function() bar:SetFillStyle(case[2]) end)
                if accepted then
                    failures[#failures + 1] = case[1] .. " accepted against simulator policy"
                elseif bar:GetFillStyle() ~= Enum.StatusBarFillStyle.Center then
                    failures[#failures + 1] = case[1] .. " rejection changed prior valid style"
                end
            end
            return table.concat(failures, "\n")
            "#,
        )
        .unwrap();
    assert_eq!(failures, "");
}

// ============================================================================
// ColorSelect: SetColorRGB / GetColorRGB
// ============================================================================

#[test]
fn test_colorselect_rgb() {
    let env = WowLuaEnv::new().unwrap();

    env.exec(
        r#"
        local cs = CreateFrame("ColorSelect", "TestCS", UIParent)
        cs:SetColorRGB(0.5, 0.6, 0.7)
    "#,
    )
    .unwrap();

    let (r, g, b): (f64, f64, f64) = env.eval("return TestCS:GetColorRGB()").unwrap();
    assert!((r - 0.5).abs() < 0.001);
    assert!((g - 0.6).abs() < 0.001);
    assert!((b - 0.7).abs() < 0.001);
}

#[test]
fn test_colorselect_rgb_defaults() {
    let env = WowLuaEnv::new().unwrap();

    env.exec(r#"local cs = CreateFrame("ColorSelect", "TestCSDef", UIParent)"#)
        .unwrap();

    let (r, g, b): (f64, f64, f64) = env.eval("return TestCSDef:GetColorRGB()").unwrap();
    assert_eq!(r, 1.0);
    assert_eq!(g, 1.0);
    assert_eq!(b, 1.0);
}

#[test]
fn test_colorselect_rgb_notifies_script_and_hook_with_committed_color() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        local picker = CreateFrame("ColorSelect", nil, UIParent)
        picker:SetColorAlpha(0.35)
        local scriptCalls, hookCalls = 0, 0
        picker:SetScript("OnColorSelect", function(self, r, g, b)
            scriptCalls = scriptCalls + 1
            local currentR, currentG, currentB = self:GetColorRGB()
            assert(self == picker and r == 0.2 and g == 0.4 and b == 0.6,
                "script received wrong color or self")
            assert(currentR == r and currentG == g and currentB == b,
                "script ran before color was committed")
            assert(self:GetColorAlpha() == 0.35, "RGB update changed alpha")
            self:SetColorRGB(r, g, b) -- Same-value assignment must not recurse.
        end)
        picker:HookScript("OnColorSelect", function(self, r, g, b)
            hookCalls = hookCalls + 1
            assert(self == picker and r == 0.2 and g == 0.4 and b == 0.6,
                "hook received wrong color or self")
        end)
        picker:SetColorRGB(0.2, 0.4, 0.6)
        local r, g, b = picker:GetColorRGB()
        assert(r == 0.2 and g == 0.4 and b == 0.6, "RGB setter did not store color")
        assert(picker:GetColorAlpha() == 0.35, "RGB setter did not preserve alpha")
        assert(scriptCalls == 1 and hookCalls == 1,
            "RGB change must notify script and hook once")
        "#,
    )
    .unwrap();
    assert!(
        env.state().borrow().lua_errors.is_empty(),
        "{:?}",
        env.state().borrow().lua_errors
    );
}

#[test]
#[cfg(feature = "client-retail")]
fn test_retail_color_picker_setup_and_hex_entry_update_real_consumer() {
    crate::common::blizzard_addon_harness::with_blizzard_addon_closure(
        &["Blizzard_ColorPickerFrame"],
        &[],
        |env, loaded| {
            assert!(
                loaded
                    .iter()
                    .any(|addon| addon == "Blizzard_ColorPickerFrame")
            );
            assert!(
                env.state().borrow().lua_errors.is_empty(),
                "ColorPickerFrame closure load errors: {:?}",
                env.state().borrow().lua_errors
            );
            let (setup_color, hex, setup_calls):
                (bool, String, i64) = env.eval(r#"
                local frame = ColorPickerFrame
                assert(frame and frame.Content and frame.Content.ColorPicker and frame.Content.HexBox)
                ColorPickerConsumerCalls = 0
                frame:SetupColorPickerAndShow({r=0.2, g=0.4, b=0.6,
                    swatchFunc=function() ColorPickerConsumerCalls = ColorPickerConsumerCalls + 1 end})
                local r, g, b = frame:GetColorRGB()
                return r == 0.2 and g == 0.4 and b == 0.6,
                    frame.Content.HexBox:GetText(), ColorPickerConsumerCalls
                "#).expect("unchanged Retail SetupColorPickerAndShow should execute");
            assert_color_picker_swatch(env, "ColorSwatchOriginal", [0.2, 0.4, 0.6]);
            assert_color_picker_swatch(env, "ColorSwatchCurrent", [0.2, 0.4, 0.6]);
            let (hex_color, hex_calls): (bool, i64) = env
                .eval(
                    r#"
                local box = ColorPickerFrame.Content.HexBox
                box:SetText("804020")
                box:OnEnterPressed()
                local r, g, b = ColorPickerFrame:GetColorRGB()
                return math.abs(r - 128/255) < 0.001 and math.abs(g - 64/255) < 0.001
                    and math.abs(b - 32/255) < 0.001, ColorPickerConsumerCalls
                "#,
                )
                .expect("unchanged Retail HexBox:OnEnterPressed should execute");
            assert!(
                env.state().borrow().lua_errors.is_empty(),
                "ColorPickerFrame interaction errors: {:?}",
                env.state().borrow().lua_errors
            );
            assert!(
                setup_color && hex_color,
                "setter color control failed: setup={setup_color}, hex={hex_color}"
            );
            assert_eq!(hex, "336699", "real setup must populate hex box");
            assert_eq!(setup_calls, 1, "real setup must call caller swatchFunc");
            assert_color_picker_swatch(
                env,
                "ColorSwatchCurrent",
                [128.0 / 255.0, 64.0 / 255.0, 32.0 / 255.0],
            );
            assert_eq!(hex_calls, 2, "real hex entry must call caller swatchFunc");
        },
    );
}

#[test]
#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
fn original_color_picker_clamps_opening_opacity() {
    crate::common::blizzard_addon_harness::with_blizzard_addon_closure(
        &["Blizzard_ColorPickerFrame"],
        &[],
        |env, loaded| {
            assert!(
                loaded
                    .iter()
                    .any(|name| name == "Blizzard_ColorPickerFrame")
            );
            env.exec(
                r#"
                local frame = ColorPickerFrame
                for _, case in ipairs({{-0.25, 0}, {1.25, 1}}) do
                    frame:Hide()
                    frame:SetupColorPickerAndShow({r=0.2, g=0.4, b=0.6,
                        hasOpacity=true, opacity=case[1], swatchFunc=function() end})
                    assert(frame:GetColorAlpha() == case[2], 'opening opacity not clamped')
                end
                frame:Hide()
            "#,
            )
            .unwrap();
        },
    );
}

#[cfg(feature = "client-retail")]
fn assert_color_picker_swatch(env: &WowLuaEnv, key: &str, expected: [f32; 3]) {
    let state = env.state().borrow();
    let picker = state.widgets.get_id_by_name("ColorPickerFrame").unwrap();
    let content = state.widgets.get(picker).unwrap().children_keys["Content"];
    let swatch = state.widgets.get(content).unwrap().children_keys[key];
    // Solid fill and vertex tint are independent renderer inputs.
    let color = state.widgets.get(swatch).unwrap().color_texture.unwrap();
    for (actual, expected) in [color.r, color.g, color.b].into_iter().zip(expected) {
        assert!(
            (actual - expected).abs() < 0.001,
            "{key}: {actual} != {expected}"
        );
    }
}

// ============================================================================
// ColorSelect: SetColorHSV / GetColorHSV
// ============================================================================

#[test]
fn test_colorselect_hsv_roundtrip() {
    let env = WowLuaEnv::new().unwrap();

    env.exec(
        r#"
        local cs = CreateFrame("ColorSelect", "TestCSHSV", UIParent)
        cs:SetColorHSV(120, 0.5, 0.8)
    "#,
    )
    .unwrap();

    let (h, s, v): (f64, f64, f64) = env.eval("return TestCSHSV:GetColorHSV()").unwrap();
    assert!((h - 120.0).abs() < 0.01);
    assert!((s - 0.5).abs() < 0.01);
    assert!((v - 0.8).abs() < 0.01);
}

#[test]
fn test_colorselect_hsv_to_rgb_red() {
    let env = WowLuaEnv::new().unwrap();

    env.exec(
        r#"
        local cs = CreateFrame("ColorSelect", "TestCSRed", UIParent)
        cs:SetColorHSV(0, 1, 1)
    "#,
    )
    .unwrap();

    // HSV(0, 1, 1) should be pure red RGB(1, 0, 0)
    let (r, g, b): (f64, f64, f64) = env.eval("return TestCSRed:GetColorRGB()").unwrap();
    assert!((r - 1.0).abs() < 0.01);
    assert!(g.abs() < 0.01);
    assert!(b.abs() < 0.01);
}

#[test]
fn test_colorselect_hsv_to_rgb_green() {
    let env = WowLuaEnv::new().unwrap();

    env.exec(
        r#"
        local cs = CreateFrame("ColorSelect", "TestCSGreen", UIParent)
        cs:SetColorHSV(120, 1, 1)
    "#,
    )
    .unwrap();

    // HSV(120, 1, 1) should be pure green RGB(0, 1, 0)
    let (r, g, b): (f64, f64, f64) = env.eval("return TestCSGreen:GetColorRGB()").unwrap();
    assert!(r.abs() < 0.01);
    assert!((g - 1.0).abs() < 0.01);
    assert!(b.abs() < 0.01);
}

#[test]
fn test_colorselect_rgb_to_hsv_conversion() {
    let env = WowLuaEnv::new().unwrap();

    // Set via RGB, then read via HSV
    env.exec(
        r#"
        local cs = CreateFrame("ColorSelect", "TestCSConv", UIParent)
        cs:SetColorRGB(1, 0, 0)
    "#,
    )
    .unwrap();

    // Pure red should be HSV(0, 1, 1)
    let (h, s, v): (f64, f64, f64) = env.eval("return TestCSConv:GetColorHSV()").unwrap();
    assert!(h.abs() < 0.01, "Hue for red should be ~0, got {}", h);
    assert!(
        (s - 1.0).abs() < 0.01,
        "Saturation for red should be 1, got {}",
        s
    );
    assert!(
        (v - 1.0).abs() < 0.01,
        "Value for red should be 1, got {}",
        v
    );
}

#[test]
fn test_colorselect_alpha_defaults_to_one_and_round_trips() {
    let env = WowLuaEnv::new().unwrap();

    env.exec(
        r#"
        local cs = CreateFrame("ColorSelect", "TestCSAlpha", UIParent)
    "#,
    )
    .unwrap();

    let default_alpha: f64 = env.eval("return TestCSAlpha:GetColorAlpha()").unwrap();
    assert!(
        (default_alpha - 1.0).abs() < 0.001,
        "ColorSelect alpha should default to fully opaque"
    );

    env.exec("TestCSAlpha:SetColorAlpha(0.35)").unwrap();

    let alpha: f64 = env.eval("return TestCSAlpha:GetColorAlpha()").unwrap();
    assert!((alpha - 0.35).abs() < 0.001);
}

#[test]
fn test_colorselect_alpha_is_preserved_across_rgb_and_hsv_updates() {
    let env = WowLuaEnv::new().unwrap();

    env.exec(
        r#"
        local cs = CreateFrame("ColorSelect", "TestCSAlphaPreserve", UIParent)
        cs:SetColorRGB(0.2, 0.3, 0.4)
        cs:SetColorAlpha(0.6)
        cs:SetColorHSV(120, 0.5, 0.8)
    "#,
    )
    .unwrap();

    let (alpha, r, g, b, h, s, v): (f64, f64, f64, f64, f64, f64, f64) = env
        .eval(
            r#"
            local r, g, b = TestCSAlphaPreserve:GetColorRGB()
            local h, s, v = TestCSAlphaPreserve:GetColorHSV()
            return TestCSAlphaPreserve:GetColorAlpha(), r, g, b, h, s, v
            "#,
        )
        .unwrap();

    assert!(
        (alpha - 0.6).abs() < 0.001,
        "SetColorHSV should not wipe stored alpha"
    );
    assert!((r - 0.4).abs() < 0.01);
    assert!((g - 0.8).abs() < 0.01);
    assert!((b - 0.4).abs() < 0.01);
    assert!((h - 120.0).abs() < 0.01);
    assert!((s - 0.5).abs() < 0.01);
    assert!((v - 0.8).abs() < 0.01);

    env.exec("TestCSAlphaPreserve:SetColorRGB(0.9, 0.1, 0.2)")
        .unwrap();
    let (alpha_after_rgb, r_after_rgb, g_after_rgb, b_after_rgb): (f64, f64, f64, f64) = env
        .eval(
            r#"
            local r, g, b = TestCSAlphaPreserve:GetColorRGB()
            return TestCSAlphaPreserve:GetColorAlpha(), r, g, b
            "#,
        )
        .unwrap();

    assert!(
        (alpha_after_rgb - 0.6).abs() < 0.001,
        "SetColorRGB should not wipe stored alpha"
    );
    assert!((r_after_rgb - 0.9).abs() < 0.01);
    assert!((g_after_rgb - 0.1).abs() < 0.01);
    assert!((b_after_rgb - 0.2).abs() < 0.01);
}

#[test]
fn test_colorselect_texture_getters_default_nil() {
    let env = WowLuaEnv::new().unwrap();

    env.exec(r#"local cs = CreateFrame("ColorSelect", "TestCSTexNil", UIParent)"#)
        .unwrap();

    let getters_are_nil: (bool, bool, bool, bool, bool, bool) = env
        .eval(
            r#"
            return TestCSTexNil:GetColorAlphaTexture() == nil,
                   TestCSTexNil:GetColorAlphaThumbTexture() == nil,
                   TestCSTexNil:GetColorValueTexture() == nil,
                   TestCSTexNil:GetColorValueThumbTexture() == nil,
                   TestCSTexNil:GetColorWheelTexture() == nil,
                   TestCSTexNil:GetColorWheelThumbTexture() == nil
            "#,
        )
        .unwrap();

    assert_eq!(getters_are_nil, (true, true, true, true, true, true));
}

#[test]
fn test_colorselect_primary_texture_setters_create_child_textures() {
    let env = WowLuaEnv::new().unwrap();

    env.exec(
        r#"
        local cs = CreateFrame("ColorSelect", "TestCSTex", UIParent)
        cs:SetColorAlphaTexture("Interface\\Buttons\\WHITE8X8")
        cs:SetColorValueTexture("Interface\\Buttons\\WHITE8X8")
        cs:SetColorWheelTexture("Interface\\Buttons\\WHITE8X8")
    "#,
    )
    .unwrap();

    let result: (String, String, String, String, String, String) = env
        .eval(
            r#"
            return TestCSTex:GetColorAlphaTexture():GetObjectType(),
                   TestCSTex:GetColorAlphaTexture():GetParent():GetName(),
                   TestCSTex:GetColorValueTexture():GetObjectType(),
                   TestCSTex:GetColorValueTexture():GetParent():GetName(),
                   TestCSTex:GetColorWheelTexture():GetObjectType(),
                   TestCSTex:GetColorWheelTexture():GetParent():GetName()
            "#,
        )
        .unwrap();

    assert_eq!(result.0, "Texture");
    assert_eq!(result.1, "TestCSTex");
    assert_eq!(result.2, "Texture");
    assert_eq!(result.3, "TestCSTex");
    assert_eq!(result.4, "Texture");
    assert_eq!(result.5, "TestCSTex");
}

#[test]
fn test_colorselect_thumb_texture_setters_round_trip_userdata() {
    let env = WowLuaEnv::new().unwrap();

    env.exec(
        r#"
        local cs = CreateFrame("ColorSelect", "TestCSThumbs", UIParent)
        TestCSAlphaThumb = cs:CreateTexture(nil, "ARTWORK")
        TestCSValueThumb = cs:CreateTexture(nil, "ARTWORK")
        TestCSWheelThumb = cs:CreateTexture(nil, "ARTWORK")
        cs:SetColorAlphaThumbTexture(TestCSAlphaThumb)
        cs:SetColorValueThumbTexture(TestCSValueThumb)
        cs:SetColorWheelThumbTexture(TestCSWheelThumb)
    "#,
    )
    .unwrap();

    let result: (bool, bool, bool) = env
        .eval(
            r#"
            return TestCSThumbs:GetColorAlphaThumbTexture() == TestCSAlphaThumb,
                   TestCSThumbs:GetColorValueThumbTexture() == TestCSValueThumb,
                   TestCSThumbs:GetColorWheelThumbTexture() == TestCSWheelThumb
            "#,
        )
        .unwrap();

    assert_eq!(result, (true, true, true));
}

#[test]
fn test_colorselect_clear_color_wheel_texture_clears_getter() {
    let env = WowLuaEnv::new().unwrap();

    env.exec(
        r#"
        local cs = CreateFrame("ColorSelect", "TestCSClearWheel", UIParent)
        cs:SetColorWheelTexture("Interface\\Buttons\\WHITE8X8")
        TestCSWheelBeforeClear = cs:GetColorWheelTexture()
        cs:ClearColorWheelTexture()
    "#,
    )
    .unwrap();

    let result: (bool, bool) = env
        .eval(
            r#"
            return TestCSWheelBeforeClear ~= nil,
                   TestCSClearWheel:GetColorWheelTexture() == nil
            "#,
        )
        .unwrap();
    assert!(
        result.0,
        "SetColorWheelTexture should create a retrievable wheel texture before clear"
    );
    assert!(result.1, "Cleared color wheel getter should return nil");
}

#[test]
fn test_statusbar_texture_and_color_methods_still_resolve() {
    let env = WowLuaEnv::new().unwrap();

    env.exec(
        r#"
        local sb = CreateFrame("StatusBar", "TestStatusBarMethods", UIParent)
        sb:SetStatusBarTexture("Interface\\Buttons\\WHITE8X8")
        sb:SetStatusBarColor(0.1, 0.2, 0.3, 0.4)
        sb:SetFillStyle(Enum.StatusBarFillStyle.Reverse)
    "#,
    )
    .unwrap();

    let has_texture: bool = env
        .eval("return type(TestStatusBarMethods:GetStatusBarTexture()) == 'table'")
        .unwrap();
    assert!(
        has_texture,
        "StatusBar should expose StatusBarTexture child"
    );

    let (r, g, b, a): (f32, f32, f32, f32) = env
        .eval("return TestStatusBarMethods:GetStatusBarColor()")
        .unwrap();
    assert!((r - 0.1).abs() < 0.001);
    assert!((g - 0.2).abs() < 0.001);
    assert!((b - 0.3).abs() < 0.001);
    assert!((a - 0.4).abs() < 0.001);
}

#[test]
fn test_statusbar_set_color_fill_aliases_statusbar_color_state() {
    let env = WowLuaEnv::new().unwrap();

    env.exec(
        r#"
        local sb = CreateFrame("StatusBar", "TestStatusBarColorFill", UIParent)
        sb:SetStatusBarTexture("Interface\\Buttons\\WHITE8X8")
        sb:SetColorFill(0.6, 0.5, 0.4, 0.3)
    "#,
    )
    .unwrap();

    let (r, g, b, a): (f32, f32, f32, f32) = env
        .eval("return TestStatusBarColorFill:GetStatusBarColor()")
        .unwrap();
    assert!((r - 0.6).abs() < 0.001);
    assert!((g - 0.5).abs() < 0.001);
    assert!((b - 0.4).abs() < 0.001);
    assert!((a - 0.3).abs() < 0.001);
}

#[test]
fn test_statusbar_texture_accepts_atlas_names() {
    let env = WowLuaEnv::new().unwrap();

    let result: (String, String) = env
        .eval(
            r#"
            local sb = CreateFrame("StatusBar", "TestStatusBarAtlasTexture", UIParent)
            sb:SetStatusBarTexture("UI-HUD-CooldownManager-Bar")
            local texture = sb:GetStatusBarTexture()
            return texture:GetAtlas(), texture:GetTextureFilePath()
        "#,
        )
        .unwrap();

    assert_eq!(result.0, "UI-HUD-CoolDownManager-Bar");
    assert!(
        result.1.starts_with("Interface\\"),
        "atlas-backed status bar should resolve to a concrete texture path"
    );
    assert_ne!(
        result.1, result.0,
        "atlas-backed status bar should not keep the atlas name as a raw texture path"
    );
}

#[test]
fn test_statusbar_texture_userdata_preserves_existing_atlas_source() {
    let env = WowLuaEnv::new().unwrap();

    let result: (String, String) = env
        .eval(
            r#"
            local sb = CreateFrame("StatusBar", "TestStatusBarTextureUserdata", UIParent)
            local tex = sb:CreateTexture(nil, "ARTWORK")
            tex:SetAtlas("UI-HUD-CooldownManager-Bar")
            sb:SetStatusBarTexture(tex)
            local adopted = sb:GetStatusBarTexture()
            return adopted:GetAtlas() or "", adopted:GetTextureFilePath() or ""
        "#,
        )
        .unwrap();

    assert_eq!(
        result.0, "UI-HUD-CoolDownManager-Bar",
        "SetStatusBarTexture(existingTexture) should preserve an atlas-backed child texture"
    );
    assert!(
        result.1.starts_with("Interface\\"),
        "atlas-backed adopted status bar texture should retain a resolved texture file path"
    );
}

#[test]
fn statusbar_adopts_existing_custom_texcoords_without_rotation() {
    let env = WowLuaEnv::new().unwrap();
    let coords: (f64, f64, f64, f64) = env
        .eval(
            r#"
            local bar = CreateFrame("StatusBar")
            local texture = bar:CreateTexture()
            texture:SetAtlas("UI-HUD-CooldownManager-Bar")
            assert(texture:GetAtlas() == "UI-HUD-CoolDownManager-Bar")
            texture:SetTexCoord(0.2, 0.8, 0.3, 0.7)
            local a, b, c, d = texture:GetTexCoord()
            bar:SetStatusBarTexture(texture)
            local e, f, g, h = texture:GetTexCoord()
            return e-a, f-b, g-c, h-d
            "#,
        )
        .unwrap();
    assert!(coords.0.abs() < 0.0001 && coords.1.abs() < 0.0001);
    assert!(coords.2.abs() < 0.0001 && coords.3.abs() < 0.0001);
}

#[test]
fn statusbar_rotates_texture_persists_across_source_changes() {
    let env = WowLuaEnv::new().unwrap();
    let (initial, enabled, replaced, disabled): (bool, bool, bool, bool) = env
        .eval(
            r#"
            local bar = CreateFrame("StatusBar")
            local initial = bar:GetRotatesTexture()
            bar:SetRotatesTexture(true)
            local enabled = bar:GetRotatesTexture()
            bar:SetStatusBarTexture("Interface\\Buttons\\WHITE8X8")
            bar:SetStatusBarTexture("UI-HUD-CooldownManager-Bar")
            assert(bar:GetStatusBarTexture():GetAtlas() == "UI-HUD-CoolDownManager-Bar")
            local replaced = bar:GetRotatesTexture()
            bar:SetRotatesTexture(false)
            return initial, enabled, replaced, bar:GetRotatesTexture()
            "#,
        )
        .unwrap();
    assert_eq!(
        (initial, enabled, replaced, disabled),
        (false, true, true, false)
    );
}

/// A shown bar of 200 by 20 with a fill, a range of 0 to 100 and helpers to read its fill.
const FILL_BAR: &str = r#"
    bar = CreateFrame("StatusBar", nil, UIParent)
    bar:SetSize(200, 20)
    bar:SetPoint("CENTER")
    bar:SetStatusBarTexture("Interface\\Buttons\\WHITE8X8")
    fill = bar:GetStatusBarTexture()
    -- Left and right edge, or bottom and top edge, from the left or bottom of the bar.
    function edges(vertical)
        local left, bottom, width, height = fill:GetRect()
        local barLeft, barBottom = bar:GetRect()
        local first, length = left - barLeft, width
        if vertical then first, length = bottom - barBottom, height end
        return string.format("%.1f %.1f", first, first + length)
    end
    function picture()
        return (string.format(("%.2f "):rep(8), fill:GetTexCoord()):gsub(" $", ""))
    end
"#;

/// Clean room answer 448, parts 2, 3 and 5.
#[test]
fn a_statusbar_moves_the_points_of_its_fill_in_its_frame_update() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(FILL_BAR).unwrap();
    env.exec(
        r#"
        spark = bar:CreateTexture()
        spark:SetSize(10, 10)
        spark:SetPoint("CENTER", fill, "RIGHT")
        function sparkCenter() return math.floor(spark:GetCenter() - bar:GetLeft() + 0.5) end
        bar:SetMinMaxValues(0, 100)
        bar:SetValue(50)
        assert(fill:GetWidth() == 200, "the setter does not move the fill")
        "#,
    )
    .unwrap();
    env.fire_on_update(0.01).unwrap();
    env.exec(
        r#"
        assert(edges() == "0.0 100.0" and fill:GetHeight() == 20, edges())
        assert(fill:GetNumPoints() == 4)
        local points = {}
        for i = 1, 4 do
            local point, relative, relativePoint, x, y = fill:GetPoint(i)
            assert(relative == bar and relativePoint == point)
            points[point] = x .. " " .. y
        end
        assert(points.TOPLEFT == "0 0" and points.BOTTOMLEFT == "0 0")
        assert(points.TOPRIGHT == "-100 0" and points.BOTTOMRIGHT == "-100 0")
        assert(sparkCenter() == 100)
        bar:SetValue(0)
        "#,
    )
    .unwrap();
    env.fire_on_update(0.01).unwrap();
    env.exec(
        r#"
        assert(edges() == "0.0 0.0" and fill:IsShown() and fill:IsRectValid())
        assert(sparkCenter() == 0 and spark:IsVisible())
        bar:SetValue(100)
        "#,
    )
    .unwrap();
    env.fire_on_update(0.01).unwrap();
    env.exec(r#"assert(edges() == "0.0 200.0" and sparkCenter() == 200)"#)
        .unwrap();
}

/// Clean room answer 448, parts 1, 4 and 7.
#[test]
fn the_fill_follows_direction_rotation_and_bar_size() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(FILL_BAR).unwrap();
    env.exec("bar:SetMinMaxValues(0, 100) bar:SetValue(25)")
        .unwrap();
    for (change, vertical, edges, picture) in [
        (
            "",
            false,
            "0.0 50.0",
            "0.00 0.00 0.00 1.00 0.25 0.00 0.25 1.00",
        ),
        (
            "bar:SetReverseFill(true) assert(bar:GetReverseFill())",
            false,
            "150.0 200.0",
            "0.00 0.00 0.00 1.00 0.25 0.00 0.25 1.00",
        ),
        (
            "bar:SetReverseFill(false) assert(not bar:GetReverseFill()) bar:SetWidth(100)",
            false,
            "0.0 25.0",
            "0.00 0.00 0.00 1.00 0.25 0.00 0.25 1.00",
        ),
        (
            "bar:SetRotatesTexture(true)",
            false,
            "0.0 25.0",
            "0.00 1.00 1.00 1.00 0.00 0.75 1.00 0.75",
        ),
        (
            "bar:SetOrientation('VERTICAL')",
            true,
            "0.0 5.0",
            "0.25 0.00 0.00 0.00 0.25 1.00 0.00 1.00",
        ),
        (
            "bar:SetRotatesTexture(false)",
            true,
            "0.0 5.0",
            "0.00 0.75 0.00 1.00 1.00 0.75 1.00 1.00",
        ),
    ] {
        env.exec(change).unwrap();
        // The first update reports a new bar size, the second one places the fill for it.
        env.fire_on_update(0.01).unwrap();
        env.fire_on_update(0.01).unwrap();
        let shown: (String, String) = env
            .eval(&format!("return edges({vertical}), picture()"))
            .unwrap();
        assert_eq!(
            (shown.0.as_str(), shown.1.as_str()),
            (edges, picture),
            "{change}"
        );
    }
}

/// Clean room answer 448, part 6: only a bar with a range and a value places its fill.
#[test]
fn a_statusbar_without_a_range_or_value_stays_full() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(FILL_BAR).unwrap();
    for (change, edges) in [
        ("bar:SetValue(0.5) assert(bar:GetValue() == 0)", "0.0 200.0"),
        ("bar:SetMinMaxValues(0, 1)", "0.0 200.0"),
        ("bar:SetValue(0.5)", "0.0 100.0"),
        ("bar:SetMinMaxValues(5, 5)", "0.0 0.0"),
    ] {
        env.exec(change).unwrap();
        env.fire_on_update(0.01).unwrap();
        assert_eq!(
            env.eval::<String>("return edges()").unwrap(),
            edges,
            "{change}"
        );
    }
}

/// Clean room answer 448, parts 5 and 8.
#[test]
fn a_hidden_statusbar_keeps_its_fill_and_an_equal_value_places_nothing() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(FILL_BAR).unwrap();
    env.exec("bar:SetMinMaxValues(0, 100) bar:SetValue(50)")
        .unwrap();
    env.fire_on_update(0.01).unwrap();
    for (change, edges) in [
        ("bar:Hide() bar:SetValue(10)", "0.0 100.0"),
        ("bar:Show()", "0.0 20.0"),
        (
            "fill:SetPoint('TOPLEFT', bar, 'TOPLEFT', 5, 0) fill:SetPoint('BOTTOMLEFT', bar, 'BOTTOMLEFT', 5, 0) bar:SetValue(10)",
            "5.0 20.0",
        ),
        ("bar:SetValue(20)", "0.0 40.0"),
    ] {
        env.exec(change).unwrap();
        env.fire_on_update(0.01).unwrap();
        assert_eq!(
            env.eval::<String>("return edges()").unwrap(),
            edges,
            "{change}"
        );
    }
}

/// Clean room answer 448, part 9: shown = target + (shown - target) * exp(-18 * elapsed).
#[test]
fn a_statusbar_eases_out_to_its_target() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(FILL_BAR).unwrap();
    env.exec("bar:SetMinMaxValues(0, 100) bar:SetValue(0)")
        .unwrap();
    env.fire_on_update(0.01).unwrap();
    env.exec("bar:SetValue(100, 1)").unwrap();
    env.fire_on_update(0.05).unwrap();
    // 1 - exp(-0.9) is 0.5934: 118.7 units, 81.3 empty units round up to 82.
    env.exec(
        r#"
        assert(edges() == "0.0 118.0" and bar:IsInterpolating(), edges())
        assert(bar:GetValue() == 100)
        "#,
    )
    .unwrap();
    env.fire_on_update(1.0).unwrap();
    env.exec(r#"assert(edges() == "0.0 200.0" and not bar:IsInterpolating())"#)
        .unwrap();
}

#[test]
#[cfg(feature = "retail-12-0-0")]
fn a_timer_drives_the_fill_until_a_range_replaces_it() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(FILL_BAR).unwrap();
    env.exec(
        r#"
        local duration = C_DurationUtil.CreateDuration()
        duration:SetTimeFromStart(GetTime(), 1000000)
        bar:SetTimerDuration(duration, 0, Enum.StatusBarTimerDirection.ElapsedTime)
        "#,
    )
    .unwrap();
    for (change, edges) in [
        ("bar:SetValue(50)", "0.0 0.0"),
        ("bar:SetMinMaxValues(0, 100)", "0.0 0.0"),
        ("bar:SetValue(50)", "0.0 100.0"),
    ] {
        env.exec(change).unwrap();
        env.fire_on_update(0.01).unwrap();
        assert_eq!(
            env.eval::<String>("return edges()").unwrap(),
            edges,
            "{change}"
        );
    }
}

/// Clean-room answer 449, parts 1 and 2.
#[test]
fn another_texture_object_replaces_the_fill() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(FILL_BAR).unwrap();
    env.exec(
        r#"
        local other = CreateFrame("StatusBar", nil, UIParent)
        other:SetStatusBarTexture("Interface\\Buttons\\WHITE8X8")
        local new = other:GetStatusBarTexture()
        new:SetDrawLayer("OVERLAY", 3)
        new:Hide()
        assert(bar:SetStatusBarTexture(new) == true)
        assert(bar:GetStatusBarTexture() == new and other:GetStatusBarTexture() == nil)
        assert(new:GetParent() == bar and new:IsShown())
        local layer, level = new:GetDrawLayer()
        assert(layer == "ARTWORK" and level == 0)
        assert(not fill:IsShown() and fill:GetParent() == bar and fill:GetNumPoints() > 0)

        new:Hide()
        assert(bar:SetStatusBarTexture(new) == true and not new:IsShown(), "the same object")

        local placed = bar:CreateTexture()
        placed:SetPoint("CENTER", 7, 0)
        bar:SetStatusBarTexture(placed)
        assert(placed:GetNumPoints() == 1 and select(4, placed:GetPoint(1)) == 7)
        "#,
    )
    .unwrap();
}

/// Clean-room answer 449, parts 3 to 5.
#[test]
fn a_file_or_nil_keeps_the_fill_object_and_shows_it() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(FILL_BAR).unwrap();
    env.exec(
        r#"
        local image = fill:GetTexture()
        assert(image)
        for _, asset in ipairs({"Interface\\Buttons\\WHITE8X8", "nil"}) do
            fill:Hide()
            fill:SetDrawLayer("OVERLAY", 3)
            if asset == "nil" then asset = nil end
            bar:SetStatusBarTexture(asset)
            local layer, level = fill:GetDrawLayer()
            assert(bar:GetStatusBarTexture() == fill and fill:IsShown())
            assert(layer == "ARTWORK" and level == 0 and fill:GetTexture() == image)
        end
        for _, wrong in ipairs({true, bar, bar:CreateFontString()}) do
            local ok, message = pcall(bar.SetStatusBarTexture, bar, wrong)
            assert(not ok and message:find("Usage: local success = self:SetStatusBarTexture(asset)", 1, true))
        end
        assert(not pcall(bar.SetStatusBarTexture, bar))
        assert(fill:GetTexture() == image)
        bar:SetStatusBarTexture(0)
        assert(bar:GetStatusBarTexture() == fill and fill:GetTexture() == nil)
        local empty = CreateFrame("StatusBar")
        empty:SetStatusBarTexture(nil)
        assert(empty:GetStatusBarTexture() and empty:GetStatusBarTexture():GetTexture() == nil)
        "#,
    )
    .unwrap();
}

#[test]
#[cfg(not(feature = "client-wrath"))]
fn set_status_bar_texture_returns_false_without_an_image() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(FILL_BAR).unwrap();
    env.exec(
        r#"
        assert(bar:SetStatusBarTexture(nil) == false)
        assert(bar:SetStatusBarTexture("") == false)
        assert(bar:SetStatusBarTexture(0) == false)
        assert(bar:SetStatusBarTexture("Interface\\Buttons\\WHITE8X8") == true)
        "#,
    )
    .unwrap();
}

/// Clean room answers 448, part 7, and 456, part 3.
#[test]
fn the_next_fill_update_replaces_the_coordinates_of_a_script() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(FILL_BAR).unwrap();
    env.exec("bar:SetOrientation('VERTICAL') fill:SetTexCoord(0.2, 0.8, 0.1, 0.9)")
        .unwrap();
    env.fire_on_update(0.01).unwrap();
    let own = "0.20 0.10 0.20 0.90 0.80 0.10 0.80 0.90";
    assert_eq!(env.eval::<String>("return picture()").unwrap(), own);

    env.exec("bar:SetMinMaxValues(0, 100) bar:SetValue(25)")
        .unwrap();
    env.fire_on_update(0.01).unwrap();
    assert_eq!(
        env.eval::<String>("return picture()").unwrap(),
        "0.00 0.75 0.00 1.00 1.00 0.75 1.00 1.00"
    );
}

#[test]
fn a_tiled_fill_keeps_its_picture_and_an_atlas_fill_is_cropped() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(FILL_BAR).unwrap();
    env.exec("bar:SetMinMaxValues(0, 100) bar:SetValue(50) fill:SetHorizTile(true)")
        .unwrap();
    // The width of 100 holds 12.5 repeats of the file.
    let repeats = "0.00 0.00 0.00 1.00 12.50 0.00 12.50 1.00";
    env.fire_on_update(0.01).unwrap();
    let shown: (String, String) = env.eval("return edges(), picture()").unwrap();
    assert_eq!((shown.0.as_str(), shown.1.as_str()), ("0.0 100.0", repeats));

    env.exec("bar:SetRotatesTexture(true) bar:SetStatusBarTexture('UI-HUD-CooldownManager-Bar') fill:SetHorizTile(false)")
        .unwrap();
    env.fire_on_update(0.01).unwrap();
    assert_eq!(
        env.eval::<String>("return picture()").unwrap(),
        "0.00 1.00 1.00 1.00 0.00 0.50 1.00 0.50"
    );
}

#[test]
fn test_statusbar_interpolation_methods_track_target_and_displayed_value() {
    let env = WowLuaEnv::new().unwrap();

    let result: (f64, f64, bool, f64, bool) = env
        .eval(
            r#"
            local sb = CreateFrame("StatusBar", "TestStatusBarInterpolation", UIParent)
            sb:SetMinMaxValues(0, 1)
            sb:SetValue(0.25)
            sb:SetValue(0.75, 1)
            local targetValue = sb:GetValue()
            local displayedValue = sb:GetInterpolatedValue()
            local isInterpolating = sb:IsInterpolating()
            sb:SetToTargetValue()
            local snappedValue = sb:GetInterpolatedValue()
            local isStillInterpolating = sb:IsInterpolating()
            return targetValue, displayedValue, isInterpolating, snappedValue, isStillInterpolating
        "#,
        )
        .unwrap();

    assert!((result.0 - 0.75).abs() < 0.001);
    assert!(
        (result.1 - 0.25).abs() < 0.001,
        "displayed value should remain at the previous bar value until snapped"
    );
    assert!(result.2, "status bar should report active interpolation");
    assert!((result.3 - 0.75).abs() < 0.001);
    assert!(
        !result.4,
        "SetToTargetValue should finish interpolation and clear the flag"
    );
}

#[test]
fn test_statusbar_set_min_max_values_clamps_existing_value() {
    let env = WowLuaEnv::new().unwrap();

    let result: (f64, f64, f64, f64, f64, f64) = env
        .eval(
            r#"
            local sb = CreateFrame("StatusBar", "TestStatusBarMinMax", UIParent)
            sb:SetMinMaxValues(0, 100)
            sb:SetValue(80)

            sb:SetMinMaxValues(10, 50)
            local upperMin, upperMax = sb:GetMinMaxValues()
            local upperValue = sb:GetValue()

            sb:SetValue(20)
            sb:SetMinMaxValues(30, 40)
            local lowerMin, lowerMax = sb:GetMinMaxValues()
            local lowerValue = sb:GetValue()
            return upperMin, upperMax, upperValue, lowerMin, lowerMax, lowerValue
        "#,
        )
        .unwrap();

    assert_eq!((result.0, result.1, result.2), (10.0, 50.0, 50.0));
    assert_eq!((result.3, result.4, result.5), (30.0, 40.0, 30.0));
}

#[test]
fn test_statusbar_desaturation_methods_share_persisted_state() {
    let env = WowLuaEnv::new().unwrap();

    let result: (f64, bool, bool, f64, bool, bool) = env
        .eval(
            r#"
            local sb = CreateFrame("StatusBar", "TestStatusBarDesaturation", UIParent)
            sb:SetStatusBarTexture("Interface\\Buttons\\WHITE8X8")
            local texture = sb:GetStatusBarTexture()

            sb:SetStatusBarDesaturation(0.4)
            local normalized = sb:GetStatusBarDesaturation()
            local isDesaturated = sb:IsStatusBarDesaturated()
            local textureIsDesaturated = texture:IsDesaturated()

            sb:SetStatusBarDesaturated(false)
            local clearedNormalized = sb:GetStatusBarDesaturation()
            local clearedBool = sb:IsStatusBarDesaturated()
            local clearedTexture = texture:IsDesaturated()

            return normalized, isDesaturated, textureIsDesaturated, clearedNormalized, clearedBool, clearedTexture
        "#,
        )
        .unwrap();

    assert!((result.0 - 0.4).abs() < 0.001);
    assert!(
        result.1,
        "normalized desaturation should mark the status bar desaturated"
    );
    assert!(
        result.2,
        "status bar texture child should inherit desaturation"
    );
    assert_eq!(result.3, 0.0);
    assert!(
        !result.4,
        "bool state should clear through SetStatusBarDesaturated(false)"
    );
    assert!(
        !result.5,
        "texture state should clear through SetStatusBarDesaturated(false)"
    );
}

#[cfg(feature = "retail-12-0-0")]
#[test]
fn test_fontstring_scale_mode_numeric_enum_values() {
    let env = WowLuaEnv::new().unwrap();
    let values: (f64, f64) = env
        .eval("return Enum.FontStringScaleAnimationMode.FontSize, Enum.FontStringScaleAnimationMode.Vertex")
        .unwrap();
    assert_eq!(values, (0.0, 1.0));
}

#[cfg(feature = "retail-12-0-0")]
#[test]
fn test_fontstring_scale_mode_explicit_roundtrip() {
    let env = WowLuaEnv::new().unwrap();
    env.eval::<()>(
        r#"
        local text = UIParent:CreateFontString()
        for _, mode in ipairs({0, 1, 0}) do
            text:SetScaleAnimationMode(mode)
            assert(text:GetScaleAnimationMode() == mode, "explicit scale mode must roundtrip")
        end
    "#,
    )
    .unwrap();
}

#[cfg(feature = "retail-12-0-0")]
#[test]
fn test_fontstring_scale_mode_instance_isolation() {
    let env = WowLuaEnv::new().unwrap();
    env.eval::<()>(
        r#"
        local first = UIParent:CreateFontString()
        local second = UIParent:CreateFontString()
        first:SetScaleAnimationMode(0)
        second:SetScaleAnimationMode(1)
        assert(first:GetScaleAnimationMode() == 0)
        assert(second:GetScaleAnimationMode() == 1)
        first:SetScaleAnimationMode(1)
        second:SetScaleAnimationMode(0)
        assert(first:GetScaleAnimationMode() == 1)
        assert(second:GetScaleAnimationMode() == 0)
    "#,
    )
    .unwrap();
}

#[cfg(feature = "retail-12-0-0")]
#[test]
fn test_fontstring_scale_mode_return_arities() {
    let env = WowLuaEnv::new().unwrap();
    env.eval::<()>(
        r#"
        local text = UIParent:CreateFontString()
        for _, mode in ipairs({0, 1}) do
            assert(select('#', text:SetScaleAnimationMode(mode)) == 0, "setter returns no values")
            assert(select('#', text:GetScaleAnimationMode()) == 1, "getter returns one value")
            assert(type(text:GetScaleAnimationMode()) == 'number', "getter returns a number")
        end
    "#,
    )
    .unwrap();
}

#[test]
fn test_statusbar_timer_duration_round_trips_duration_object() {
    let env = WowLuaEnv::new().unwrap();

    let result: (bool, String, bool) = env
        .eval(
            r#"
            local sb = CreateFrame("StatusBar", "TestStatusBarTimerDuration", UIParent)
            local duration = C_DurationUtil.CreateDuration()
            duration.debugTag = "statusbar-timer"
            sb:SetTimerDuration(duration, Enum.StatusBarInterpolation.Immediate, Enum.StatusBarTimerDirection.RemainingTime)
            local stored = sb:GetTimerDuration()
            return rawequal(duration, stored), stored.debugTag, type(stored) == "userdata"
        "#,
        )
        .unwrap();

    assert!(
        result.0,
        "GetTimerDuration should return the same duration object"
    );
    assert_eq!(result.1, "statusbar-timer");
    assert!(
        result.2,
        "status bar timer should stay a LuaDurationObject userdata"
    );
}
