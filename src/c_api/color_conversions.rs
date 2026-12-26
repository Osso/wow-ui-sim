//! Unpacked HSL/HSV conversions. VERIFIED (clean-room Q4, Retail and
//! Mists 5.5.4): hue is degrees clamped to [0, 360] (the -1 achromatic
//! sentinel passes through), S/V/L clamp to [0, 1], a nil/non-number
//! argument raises a Lua error, and RGB->HSV keeps NaN until RGB
//! validation. Forever is INFERRED from the same leaves.
//! INFERRED (Forever): same conversion leaves as Retail/Mists.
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
    // VERIFIED: conversions exist on Retail and Mists (identical leaves).
    // Forever is INFERRED. PTR has all four functions and uses the Retail
    // model here; its degrees are INFERRED. Its ConvertHSVToRGB checks S==0
    // before the H and V ranges, and the full semantics are UNKNOWN.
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

fn required_number(state: &mut LuaState, index: i32) -> LuaResult<f64> {
    // VERIFIED (Q4): nil/missing/non-number raises.
    f64::from_stack(state, index)
        .map_err(|_| rilua::runtime_error("ColorUtil conversion expects a number argument"))
}

fn conversion_number(state: &mut LuaState, index: i32) -> LuaResult<f64> {
    // VERIFIED (Q4): NaN becomes 0 for HSV/HSL inputs.
    Ok(match required_number(state, index)? {
        value if value.is_nan() => 0.0,
        value => value,
    })
}

fn read_hsv_color(state: &mut LuaState) -> LuaResult<(f64, f64, f64)> {
    let hue = conversion_number(state, 1)?;
    let saturation = conversion_number(state, 2)?.clamp(0.0, 1.0);
    let value = conversion_number(state, 3)?.clamp(0.0, 1.0);
    // VERIFIED (Q4): hue -1 sentinel passes; other hues clamp to [0, 360].
    let hue = if hue == -1.0 {
        hue
    } else {
        hue.clamp(0.0, 360.0)
    };
    Ok((hue, saturation, value))
}

fn read_rgb_color(state: &mut LuaState) -> LuaResult<(f64, f64, f64)> {
    Ok((
        required_number(state, 1)?,
        required_number(state, 2)?,
        required_number(state, 3)?,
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
    // VERIFIED (Q4): H=-1 with S=0 returns the gray (V,V,V).
    if hue == -1.0 && saturation == 0.0 {
        return push_color(state, (value, value, value));
    }
    // VERIFIED (Q4): out-of-range hue returns black outside the sentinel.
    if !(0.0..=360.0).contains(&hue) {
        return push_color(state, (0.0, 0.0, 0.0));
    }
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
    // VERIFIED (Q4): any channel outside [0,1] returns (-1, 0, 0).
    if [red, green, blue].iter().any(|c| !(0.0..=1.0).contains(c)) {
        return push_color(state, (-1.0, 0.0, 0.0));
    }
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
const COLOR_UTIL_DEGREE_PROBE: &str = r#"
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
const COLOR_UTIL_EDGE_PROBE: &str = r#"
        local function near(actual, expected) assert(math.abs(actual - expected) < 0.000001) end
        assert(C_ColorUtil.ConvertRGBToHSV(0, 0, 0) == -1)
        assert(C_ColorUtil.ConvertRGBToHSV(0.5, 0.5, 0.5) == -1)
        local ih, is, iv = C_ColorUtil.ConvertRGBToHSV(2, 0, 0)
        assert(ih == -1 and is == 0 and iv == 0)
        ih, is, iv = C_ColorUtil.ConvertRGBToHSV(0/0, 1, 1)
        assert(ih == -1 and is == 0 and iv == 0)
        local ir, ig, ib = C_ColorUtil.ConvertHSVToRGB(720, 1, 1)
        assert(ir == 1 and ig == 0 and ib == 0)
        ir, ig, ib = C_ColorUtil.ConvertHSVToRGB(-1, 1, 1)
        assert(ir == 0 and ig == 0 and ib == 0)
        local r, g, b = C_ColorUtil.ConvertHSVToRGB(-1, 0, 0.5)
        near(r, 0.5); near(g, 0.5); near(b, 0.5)
        assert(not pcall(C_ColorUtil.ConvertRGBToHSV, nil, 0, 0))
        assert(not pcall(C_ColorUtil.ConvertHSVToRGB, 0, nil, 1))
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
    let env = crate::lua_api::WowLuaEnv::new().unwrap();
    env.exec(COLOR_UTIL_DEGREE_PROBE).unwrap();
    // The native edges of PTR are UNKNOWN.
    if ACTIVE != ClientProfile::Ptr {
        env.exec(COLOR_UTIL_EDGE_PROBE).unwrap();
    }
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
