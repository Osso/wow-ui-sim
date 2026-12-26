//! Unpacked HSL/HSV conversions. VERIFIED (clean-room 293 and 301; Retail, PTR
//! and Mists): the argument reader limits every number before the conversion.
//! Hue is in degrees, 0 to 360 without a wrap; all other values are 0 to 1; NaN
//! is 0. A grey color gives hue -1. A missing or nil argument raises an error
//! (INFERRED). Forever is INFERRED.
use super::ensure_namespace;
use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::methods::{create_string, table_get_static, val_to_string};
use crate::lua_bridge::{FromStack, stack_val, table_set_rust_fn_static};
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val};

pub(super) fn register(state: &mut LuaState) -> LuaResult<()> {
    // Wrath has no ColorUtilDocumentation declaration or cache consumer.
    if matches!(ACTIVE, ClientProfile::Wrath) {
        return Ok(());
    }
    let ns = ensure_namespace(state, "C_ColorUtil")?;
    // Era and Anniversary keep their Lua conversions.
    if matches!(
        ACTIVE,
        ClientProfile::Retail
            | ClientProfile::Ptr
            | ClientProfile::WowForever
            | ClientProfile::Mists
    ) {
        // Retail and Forever ColorUtilDocumentation.lua:11,30,51,70.
        table_set_rust_fn_static(state, ns, "ConvertHSLToHSV", hsl_to_hsv)?;
        table_set_rust_fn_static(state, ns, "ConvertHSVToRGB", hsv_to_rgb)?;
        table_set_rust_fn_static(state, ns, "ConvertHSVToHSL", hsv_to_hsl)?;
        table_set_rust_fn_static(state, ns, "ConvertRGBToHSV", rgb_to_hsv)?;
    }
    // ColorUtilDocumentation.lua: Retail 91,107,124; PTR 91,107,124; Mists 87,102,118.
    table_set_rust_fn_static(state, ns, "GenerateTextColorCode", generate_color_code)?;
    table_set_rust_fn_static(state, ns, "WrapTextInColor", wrap_text_color)?;
    table_set_rust_fn_static(state, ns, "WrapTextInColorCode", wrap_text_code)
}

pub(crate) fn register_preload_formatter(lua: &mut rilua::Lua) -> LuaResult<()> {
    let globals = lua.state_mut().global;
    table_set_rust_fn_static(
        lua.state_mut(),
        globals,
        "__wow_generate_text_color_code",
        generate_color_code,
    )
}

fn color_code(state: &mut LuaState, color: Val) -> LuaResult<String> {
    if !matches!(color, Val::Table(_)) {
        return Err(rilua::runtime_error("ColorUtil requires a color table"));
    }
    let red = color_byte(state, color, "r");
    let green = color_byte(state, color, "g");
    let blue = color_byte(state, color, "b");
    // VERIFIED (70688/70707): literal opaque alpha; RGB truncation is INFERRED.
    Ok(format!("ff{red:02x}{green:02x}{blue:02x}"))
}

fn color_byte(state: &mut LuaState, color: Val, field: &'static str) -> u8 {
    let channel = table_get_static(state, color, field)
        .as_number()
        .unwrap_or(1.0);
    (channel * 255.0).floor() as u8
}

fn generate_color_code(state: &mut LuaState) -> LuaResult<u32> {
    let code = color_code(state, stack_val(state, 1))?;
    let value = create_string(state, &code);
    state.push(value);
    Ok(1)
}

fn wrap_text_color(state: &mut LuaState) -> LuaResult<u32> {
    let code = color_code(state, stack_val(state, 2))?;
    wrap_text(state, &code)
}

fn wrap_text_code(state: &mut LuaState) -> LuaResult<u32> {
    let code = val_to_string(state, stack_val(state, 2)).unwrap_or_else(|| "ffffffff".into());
    // VERIFIED (70688/70707): the supplied code is not normalized.
    wrap_text(state, &code)
}

fn wrap_text(state: &mut LuaState, code: &str) -> LuaResult<u32> {
    let text = match stack_val(state, 1) {
        Val::Num(number) => number.to_string(),
        value => val_to_string(state, value).unwrap_or_default(),
    };
    let value = create_string(state, &format!("|c{code}{text}|r"));
    state.push(value);
    Ok(1)
}

/// VERIFIED (clean-room 293, 301): limits the number without an error; NaN is 0.
fn limited_number(state: &mut LuaState, index: i32, maximum: f64) -> LuaResult<f64> {
    let number = f64::from_stack(state, index)
        .map_err(|_| rilua::runtime_error("ColorUtil conversion expects a number argument"))?;
    Ok(if number.is_nan() {
        0.0
    } else {
        number.clamp(0.0, maximum)
    })
}

fn read_hsv_color(state: &mut LuaState) -> LuaResult<(f64, f64, f64)> {
    Ok((
        limited_number(state, 1, 360.0)?,
        limited_number(state, 2, 1.0)?,
        limited_number(state, 3, 1.0)?,
    ))
}

fn read_rgb_color(state: &mut LuaState) -> LuaResult<(f64, f64, f64)> {
    Ok((
        limited_number(state, 1, 1.0)?,
        limited_number(state, 2, 1.0)?,
        limited_number(state, 3, 1.0)?,
    ))
}

fn push_color(state: &mut LuaState, (first, second, third): (f64, f64, f64)) -> LuaResult<u32> {
    state.push(Val::Num(first));
    state.push(Val::Num(second));
    state.push(Val::Num(third));
    Ok(3)
}

fn hsl_to_hsv(state: &mut LuaState) -> LuaResult<u32> {
    let (hue, saturation, lightness) = read_hsv_color(state)?;
    let value = lightness + saturation * lightness.min(1.0 - lightness);
    let saturation = if value == 0.0 {
        0.0
    } else {
        2.0 * (1.0 - lightness / value)
    };
    push_color(state, (hue, saturation, value))
}

fn hsv_to_rgb(state: &mut LuaState) -> LuaResult<u32> {
    let (hue, saturation, value) = read_hsv_color(state)?;
    let sector = (hue / 60.0).floor();
    let fraction = hue / 60.0 - sector;
    let p = value * (1.0 - saturation);
    let q = value * (1.0 - saturation * fraction);
    let t = value * (1.0 - saturation * (1.0 - fraction));
    let color = match sector as u32 % 6 {
        0 => (value, t, p),
        1 => (q, value, p),
        2 => (p, value, t),
        3 => (p, q, value),
        4 => (t, p, value),
        _ => (value, p, q),
    };
    push_color(state, color)
}

fn hsv_to_hsl(state: &mut LuaState) -> LuaResult<u32> {
    let (hue, saturation, value) = read_hsv_color(state)?;
    let lightness = value * (1.0 - saturation / 2.0);
    let saturation = if lightness == 0.0 || lightness == 1.0 {
        0.0
    } else {
        (value - lightness) / lightness.min(1.0 - lightness)
    };
    push_color(state, (hue, saturation, lightness))
}

fn rgb_to_hsv(state: &mut LuaState) -> LuaResult<u32> {
    let (red, green, blue) = read_rgb_color(state)?;
    let maximum = red.max(green).max(blue);
    let delta = maximum - red.min(green).min(blue);
    if delta == 0.0 {
        return push_color(state, (-1.0, 0.0, maximum));
    }
    let sector = if maximum == red {
        (green - blue) / delta
    } else if maximum == green {
        (blue - red) / delta + 2.0
    } else {
        (red - green) / delta + 4.0
    };
    push_color(
        state,
        (sector.rem_euclid(6.0) * 60.0, delta / maximum, maximum),
    )
}

#[cfg(all(
    test,
    any(
        feature = "client-retail",
        feature = "client-ptr",
        feature = "client-wowforever",
        feature = "client-mists"
    )
))]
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
        -- `Color.lua:29` gives that hue to ConvertHSVToHSL.
        local grey = CreateColor(0.5, 0.5, 0.5)
        local hue, saturation, lightness, alpha = grey:GetHSL()
        assert(hue == 0 and saturation == 0 and lightness == 0.5 and alpha == 1)
        assert(not pcall(toHSV, nil, 0, 0))
        assert(not pcall(toRGB, 0, nil, 1))
    "#;

#[cfg(all(
    test,
    any(
        feature = "client-retail",
        feature = "client-ptr",
        feature = "client-wowforever",
        feature = "client-mists"
    )
))]
#[test]
fn color_util_conversions_use_degrees_and_native_edges() {
    crate::lua_api::WowLuaEnv::new()
        .unwrap()
        .exec(COLOR_UTIL_CONVERSION_PROBE)
        .unwrap();
}

#[cfg(all(test, any(feature = "client-retail", feature = "client-wowforever")))]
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

#[cfg(all(test, any(feature = "client-retail", feature = "client-wowforever")))]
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
