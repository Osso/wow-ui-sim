//! Unpacked HSL/HSV conversions. The hue unit is a normalized turn.
//! Preserve the simulator's existing normalized-input color arithmetic.
use super::ensure_namespace;
use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::methods::{create_string, table_get_static, val_to_string};
use crate::lua_bridge::{FromStack, stack_val, table_set_rust_fn_static};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

pub(super) fn register(state: &mut LuaState) -> LuaResult<()> {
    let ns = ensure_namespace(state, "C_ColorUtil")?;
    if matches!(ACTIVE, ClientProfile::Retail | ClientProfile::WowForever) {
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

fn read_normalized_color(state: &mut LuaState) -> LuaResult<(f64, f64, f64)> {
    let hue = Option::<f64>::from_stack(state, 1)?
        .unwrap_or_default()
        .rem_euclid(1.0);
    let saturation = Option::<f64>::from_stack(state, 2)?
        .unwrap_or_default()
        .clamp(0.0, 1.0);
    let value = Option::<f64>::from_stack(state, 3)?
        .unwrap_or_default()
        .clamp(0.0, 1.0);
    Ok((hue, saturation, value))
}

fn push_color(state: &mut LuaState, (first, second, third): (f64, f64, f64)) -> LuaResult<u32> {
    state.push(Val::Num(first));
    state.push(Val::Num(second));
    state.push(Val::Num(third));
    Ok(3)
}

fn hsl_to_hsv(state: &mut LuaState) -> LuaResult<u32> {
    let (hue, saturation, lightness) = read_normalized_color(state)?;
    let value = lightness + saturation * lightness.min(1.0 - lightness);
    let saturation = if value == 0.0 {
        0.0
    } else {
        2.0 * (1.0 - lightness / value)
    };
    push_color(state, (hue, saturation, value))
}

fn hsv_to_rgb(state: &mut LuaState) -> LuaResult<u32> {
    let (hue, saturation, value) = read_normalized_color(state)?;
    let sector = (hue * 6.0).floor();
    let fraction = hue * 6.0 - sector;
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
    let (hue, saturation, value) = read_normalized_color(state)?;
    let lightness = value * (1.0 - saturation / 2.0);
    let saturation = if lightness == 0.0 || lightness == 1.0 {
        0.0
    } else {
        (value - lightness) / lightness.min(1.0 - lightness)
    };
    push_color(state, (hue, saturation, lightness))
}

fn rgb_to_hsv(state: &mut LuaState) -> LuaResult<u32> {
    let red = Option::<f64>::from_stack(state, 1)?
        .unwrap_or_default()
        .clamp(0.0, 1.0);
    let green = Option::<f64>::from_stack(state, 2)?
        .unwrap_or_default()
        .clamp(0.0, 1.0);
    let blue = Option::<f64>::from_stack(state, 3)?
        .unwrap_or_default()
        .clamp(0.0, 1.0);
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
        ((sector / 6.0).rem_euclid(1.0), delta / maximum, maximum),
    )
}

#[cfg(all(test, any(feature = "client-retail", feature = "client-wowforever")))]
#[test]
fn inverse_color_conversions_project_chromatic_and_gray_inputs() {
    crate::lua_api::WowLuaEnv::new()
        .unwrap()
        .exec(
            r#"
        local function near(lhs, rhs) assert(math.abs(lhs-rhs) < 0.00001) end
        local h,s,l = C_ColorUtil.ConvertHSVToHSL(1/3, 1, 0.8)
        near(h,1/3); near(s,1); near(l,0.4)
        h,s,l = C_ColorUtil.ConvertHSVToHSL(0.5, 0.5, 0.6)
        near(h,0.5); near(s,1/3); near(l,0.45)
        h,s,l = C_ColorUtil.ConvertHSVToHSL(0.8, 0, 1)
        near(h,0.8); near(s,0); near(l,1)
        local h,s,v = C_ColorUtil.ConvertRGBToHSV(0, 0.8, 0)
        near(h,1/3); near(s,1); near(v,0.8)
        h,s,v = C_ColorUtil.ConvertRGBToHSV(0.6, 0.3, 0.6)
        near(h,5/6); near(s,0.5); near(v,0.6)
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
        local h,s,v = C_ColorUtil.ConvertHSLToHSV(1/3, 1, 0.5)
        near(h,1/3); near(s,1); near(v,1)
        h,s,v = C_ColorUtil.ConvertHSLToHSV(0.25, 0.5, 0.4)
        near(h,0.25); near(s,2/3); near(v,0.6)
        h,s,v = C_ColorUtil.ConvertHSLToHSV(0, 0, 0)
        near(h,0); near(s,0); near(v,0)
        local r,g,b = C_ColorUtil.ConvertHSVToRGB(1/3, 1, 0.8)
        near(r,0); near(g,0.8); near(b,0)
        r,g,b = C_ColorUtil.ConvertHSVToRGB(0.5, 0.5, 0.6)
        near(r,0.3); near(g,0.6); near(b,0.6)
        r,g,b = C_ColorUtil.ConvertHSVToRGB(0.8, 0, 0.4)
        near(r,0.4); near(g,0.4); near(b,0.4)
    "#,
        )
        .unwrap();
}
