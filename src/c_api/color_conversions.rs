//! Unpacked HSL/HSV conversions. The hue unit is a normalized turn.
//! Preserve the simulator's existing normalized-input color arithmetic.
use super::ensure_namespace;
use crate::lua_bridge::{FromStack, table_set_rust_fn_static};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

pub(super) fn register(state: &mut LuaState) -> LuaResult<()> {
    // Retail and Forever ColorUtilDocumentation.lua:11,51.
    let ns = ensure_namespace(state, "C_ColorUtil")?;
    table_set_rust_fn_static(state, ns, "ConvertHSLToHSV", hsl_to_hsv)?;
    table_set_rust_fn_static(state, ns, "ConvertHSVToRGB", hsv_to_rgb)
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

#[cfg(test)]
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
