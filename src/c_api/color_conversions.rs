pub(super) use sim_system::c_api::color_conversions::register;
#[cfg(all(test, not(feature = "client-wrath")))]
const COLOR_UTIL_CONVERSION_PROBE: &str = r#"
        local function near(actual, expected) assert(math.abs(actual - expected) < 0.000001) end
        local h, s, v = C_ColorUtil.ConvertRGBToHSV(1, 0, 0)
        near(h, 0); near(s, 1); near(v, 1)
        h, s, v = C_ColorUtil.ConvertRGBToHSV(0, 1, 0)
        near(h, 120); near(s, 1); near(v, 1)
        h, s, v = C_ColorUtil.ConvertRGBToHSV(0, 0, 1)
        near(h, 240); near(s, 1); near(v, 1)
        h, s, v = C_ColorUtil.ConvertRGBToHSV(0.25, 0.5, 0.75)
        near(h, 210); near(s, 2 / 3); near(v, 0.75)
        local r, g, b = C_ColorUtil.ConvertHSVToRGB(0, 1, 1)
        near(r, 1); near(g, 0); near(b, 0)
        r, g, b = C_ColorUtil.ConvertHSVToRGB(120, 1, 1)
        near(r, 0); near(g, 1); near(b, 0)
        local hh, ss, vv = C_ColorUtil.ConvertHSLToHSV(120, 1, 0.5)
        near(hh, 120); near(ss, 1); near(vv, 1)
        hh, ss, vv = C_ColorUtil.ConvertHSVToHSL(120, 1, 1)
        near(hh, 120); near(ss, 1); near(vv, 0.5)
        local function gives(convert, a, b, c, x, y, z)
            local first, second, third = convert(a, b, c)
            near(first, x); near(second, y); near(third, z)
        end
        local toHSV, toRGB = C_ColorUtil.ConvertRGBToHSV, C_ColorUtil.ConvertHSVToRGB
        gives(toHSV, 0, 0, 0, -1, 0, 0)
        gives(toHSV, 0.5, 0.5, 0.5, -1, 0, 0.5)
        gives(toHSV, 2, 0, 0, 0, 1, 1)
        gives(toHSV, 0/0, 1, 1, 180, 1, 1)
        gives(toRGB, 400, 1, 1, 1, 0, 0)
        gives(toRGB, -1, 1, 1, 1, 0, 0)
        gives(toRGB, -1, 0, 0.5, 0.5, 0.5, 0.5)
        gives(toRGB, 400, 0, 0.5, 0.5, 0.5, 0.5)
        gives(toRGB, 120, 0, 2, 1, 1, 1)
        gives(toRGB, 120, 0, -1, 0, 0, 0)
        gives(toRGB, 120, -3, 0.5, 0.5, 0.5, 0.5)
        -- The hue -1 of a grey color goes in as 0.
        gives(C_ColorUtil.ConvertHSLToHSV, -1, 0, 0.5, 0, 0, 0.5)
        gives(C_ColorUtil.ConvertHSVToHSL, -1, 0, 0.5, 0, 0, 0.5)
        assert(not pcall(toHSV, nil, 0, 0))
        assert(not pcall(toRGB, 0, nil, 1))
    "#;

#[cfg(all(test, not(feature = "client-wrath")))]
#[test]
fn color_util_conversions_use_degrees_and_native_edges() {
    crate::lua_api::WowLuaEnv::new()
        .unwrap()
        .exec(COLOR_UTIL_CONVERSION_PROBE)
        .unwrap();
}

#[cfg(all(test, not(feature = "client-wrath")))]
#[test]
fn text_color_functions_truncate_channels_and_wrap_text() {
    crate::lua_api::WowLuaEnv::new()
        .unwrap()
        .exec(
            r#"
        local orange, blue = { r = 1, g = 0.5, b = 0 }, { r = 0.25, g = 0.5, b = 0.75 }
        assert(C_ColorUtil.GenerateTextColorCode(orange) == 'ffff7f00')
        assert(C_ColorUtil.GenerateTextColorCode(blue) == 'ff3f7fbf')
        assert(C_ColorUtil.WrapTextInColorCode('Ready', 'ff112233') == '|cff112233Ready|r')
        assert(C_ColorUtil.WrapTextInColor('Ready', orange) == '|cffff7f00Ready|r')
        assert(C_ColorUtil.WrapTextInColor('', orange) == '|cffff7f00|r')
    "#,
        )
        .unwrap();
}

#[cfg(all(test, not(feature = "client-wrath")))]
#[test]
fn inverse_color_conversions_project_chromatic_and_gray_inputs() {
    crate::lua_api::WowLuaEnv::new()
        .unwrap()
        .exec(
            r#"
        local function near(lhs, rhs) assert(math.abs(lhs-rhs) < 0.00001) end
        local h,s,l = C_ColorUtil.ConvertHSVToHSL(120, 1, 0.8)
        near(h,120); near(s,1); near(l,0.4)
        h,s,l = C_ColorUtil.ConvertHSVToHSL(180, 0.5, 0.6)
        near(h,180); near(s,1/3); near(l,0.45)
        h,s,l = C_ColorUtil.ConvertHSVToHSL(288, 0, 1)
        near(h,288); near(s,0); near(l,1)
        local h,s,v = C_ColorUtil.ConvertRGBToHSV(0, 0.8, 0)
        near(h,120); near(s,1); near(v,0.8)
        h,s,v = C_ColorUtil.ConvertRGBToHSV(0.6, 0.3, 0.6)
        near(h,300); near(s,0.5); near(v,0.6)
        h,s,v = C_ColorUtil.ConvertRGBToHSV(0.4, 0.4, 0.4)
        near(h,-1); near(s,0); near(v,0.4)
    "#,
        )
        .unwrap();
}

#[cfg(all(test, not(feature = "client-wrath")))]
#[test]
fn normalized_color_conversions_project_chromatic_and_gray_inputs() {
    crate::lua_api::WowLuaEnv::new()
        .unwrap()
        .exec(
            r#"
        local function near(lhs, rhs) assert(math.abs(lhs-rhs) < 0.00001) end
        local h,s,v = C_ColorUtil.ConvertHSLToHSV(120, 1, 0.5)
        near(h,120); near(s,1); near(v,1)
        h,s,v = C_ColorUtil.ConvertHSLToHSV(90, 0.5, 0.4)
        near(h,90); near(s,2/3); near(v,0.6)
        h,s,v = C_ColorUtil.ConvertHSLToHSV(0, 0, 0)
        near(h,0); near(s,0); near(v,0)
        local r,g,b = C_ColorUtil.ConvertHSVToRGB(120, 1, 0.8)
        near(r,0); near(g,0.8); near(b,0)
        r,g,b = C_ColorUtil.ConvertHSVToRGB(180, 0.5, 0.6)
        near(r,0.3); near(g,0.6); near(b,0.6)
        r,g,b = C_ColorUtil.ConvertHSVToRGB(0.8, 0, 0.4)
        near(r,0.4); near(g,0.4); near(b,0.4)
    "#,
        )
        .unwrap();
}
