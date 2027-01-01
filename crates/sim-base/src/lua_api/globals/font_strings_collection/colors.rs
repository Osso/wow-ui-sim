use crate::lua_api::methods::create_string;
use crate::lua_api::methods::create_table;
use crate::lua_api::methods::table_get;
use crate::lua_api::methods::table_set;
use crate::lua_bridge::table_set_rust_fn_static;
use crate::lua_bridge::{FromStack, IntoStack, stack_val};
use rilua::LuaResult;
use rilua::Val;
use rilua::vm::state::LuaState;

type ColorTableRef = rilua::vm::gc::arena::GcRef<rilua::vm::table::Table>;

pub const DEBUFF_TYPE_COLORS_DATA: &[(&str, (f64, f64, f64, f64))] = &[
    ("Curse", (0.6, 0.0, 1.0, 1.0)),
    ("Disease", (0.6, 0.4, 0.0, 1.0)),
    ("Magic", (0.2, 0.6, 1.0, 1.0)),
    ("Poison", (0.0, 0.6, 0.0, 1.0)),
];

pub fn debuff_type_color(debuff_type: &str) -> Option<(f64, f64, f64, f64)> {
    DEBUFF_TYPE_COLORS_DATA
        .iter()
        .find(|(name, _)| *name == debuff_type)
        .map(|(_, color)| *color)
}

// ── Color table field accessor helpers ───────────────────────────────────────

fn color_channel(state: &mut LuaState, this: Val, key: &str, default: f64) -> f64 {
    match table_get(state, this, key) {
        Val::Num(n) => n,
        _ => default,
    }
}

fn color_rgb(state: &mut LuaState, this: Val) -> (f64, f64, f64) {
    let r = color_channel(state, this, "r", 0.0);
    let g = color_channel(state, this, "g", 0.0);
    let b = color_channel(state, this, "b", 0.0);
    (r, g, b)
}

fn color_channel_raw(state: &mut LuaState, this: Val, key: &str) -> Val {
    table_get(state, this, key)
}

fn color_rgb_raw(state: &mut LuaState, this: Val) -> (Val, Val, Val) {
    (
        color_channel_raw(state, this, "r"),
        color_channel_raw(state, this, "g"),
        color_channel_raw(state, this, "b"),
    )
}

fn color_alpha_raw(state: &mut LuaState, this: Val) -> Val {
    match color_channel_raw(state, this, "a") {
        Val::Nil => Val::Num(1.0),
        value => value,
    }
}

fn hex_from_rgb(r: f64, g: f64, b: f64) -> String {
    format!(
        "ff{:02x}{:02x}{:02x}",
        (r * 255.0) as u8,
        (g * 255.0) as u8,
        (b * 255.0) as u8
    )
}

fn color_channel_byte(value: f64) -> i64 {
    ((value * 255.0) + 0.5).floor() as i64
}

fn rgb_bytes_from_color(r: f64, g: f64, b: f64) -> (i64, i64, i64) {
    (
        color_channel_byte(r),
        color_channel_byte(g),
        color_channel_byte(b),
    )
}

// ── Color table constructor ───────────────────────────────────────────────────

fn register_color_access_methods(state: &mut LuaState, t_ref: ColorTableRef) -> LuaResult<()> {
    // VERIFIED (clean-room Q5): SetRGBA stores channels as given (nil kept),
    // alpha defaults with `a or 1`; getters return the stored values.
    table_set_rust_fn_static(state, t_ref, "GetRGB", |state| {
        let this = stack_val(state, 1);
        let (r, g, b) = color_rgb_raw(state, this);
        (r, g, b).into_stack(state)
    })?;
    table_set_rust_fn_static(state, t_ref, "GetRGBA", |state| {
        let this = stack_val(state, 1);
        let (r, g, b) = color_rgb_raw(state, this);
        let a = color_alpha_raw(state, this);
        (r, g, b, a).into_stack(state)
    })?;
    table_set_rust_fn_static(state, t_ref, "SetRGBA", |state| {
        let this = stack_val(state, 1);
        set_color_rgba(state, this)
    })?;
    table_set_rust_fn_static(state, t_ref, "SetRGB", |state| {
        let this = stack_val(state, 1);
        set_color_rgb(state, this)
    })?;
    Ok(())
}

fn register_color_byte_methods(state: &mut LuaState, t_ref: ColorTableRef) -> LuaResult<()> {
    #[cfg(not(feature = "client-wrath"))]
    table_set_rust_fn_static(state, t_ref, "GetHSL", |state| {
        let this = stack_val(state, 1);
        color_hsl(state, this)
    })?;
    table_set_rust_fn_static(state, t_ref, "GetRGBAsBytes", |state| {
        let this = stack_val(state, 1);
        let (r, g, b) = color_rgb(state, this);
        let (r, g, b) = rgb_bytes_from_color(r, g, b);
        (r, g, b).into_stack(state)
    })?;
    table_set_rust_fn_static(state, t_ref, "GetRGBAAsBytes", |state| {
        let this = stack_val(state, 1);
        let (r, g, b) = color_rgb(state, this);
        let a = color_channel(state, this, "a", 1.0);
        let (r, g, b) = rgb_bytes_from_color(r, g, b);
        (r, g, b, color_channel_byte(a)).into_stack(state)
    })?;
    Ok(())
}

fn set_color_rgba(state: &mut LuaState, this: Val) -> LuaResult<u32> {
    for (index, key) in [(2, "r"), (3, "g"), (4, "b")].iter() {
        table_set(state, this, key, stack_val(state, *index));
    }
    let alpha = match stack_val(state, 5) {
        Val::Nil | Val::Bool(false) => Val::Num(1.0),
        value => value,
    };
    table_set(state, this, "a", alpha);
    Ok(0)
}

fn set_color_rgb(state: &mut LuaState, this: Val) -> LuaResult<u32> {
    for (index, key) in [(2, "r"), (3, "g"), (4, "b")].iter() {
        table_set(state, this, key, stack_val(state, *index));
    }
    table_set(state, this, "a", Val::Num(1.0));
    Ok(0)
}

#[cfg(not(feature = "client-wrath"))]
fn color_hsl(state: &mut LuaState, this: Val) -> LuaResult<u32> {
    // VERIFIED (cache Color.lua GetHSL):
    // ConvertHSVToHSL(ConvertRGBToHSV(r, g, b)) then append `a or 1`.
    let (r, g, b) = color_rgb(state, this);
    let a = Val::Num(color_channel(state, this, "a", 1.0));
    let util = crate::c_api::global_val(state, "C_ColorUtil");
    let to_hsv = table_get(state, util, "ConvertRGBToHSV");
    let hsv = crate::lua_api::methods::call_function_state_multi(
        state,
        to_hsv,
        &[Val::Num(r), Val::Num(g), Val::Num(b)],
    )?;
    let to_hsl = table_get(state, util, "ConvertHSVToHSL");
    let hsl = crate::lua_api::methods::call_function_state_multi(state, to_hsl, &hsv)?;
    for value in hsl {
        state.push(value);
    }
    state.push(a);
    Ok(4)
}

fn register_color_hex_methods(state: &mut LuaState, t_ref: ColorTableRef) -> LuaResult<()> {
    table_set_rust_fn_static(state, t_ref, "GenerateHexColor", |state| {
        let this = stack_val(state, 1);
        let (r, g, b) = color_rgb(state, this);
        let hex = hex_from_rgb(r, g, b);
        create_string(state, &hex).into_stack(state)
    })?;
    table_set_rust_fn_static(state, t_ref, "GenerateHexColorNoAlpha", |state| {
        let this = stack_val(state, 1);
        let (r, g, b) = color_rgb(state, this);
        let (r, g, b) = rgb_bytes_from_color(r, g, b);
        let hex = format!("{r:02X}{g:02X}{b:02X}");
        create_string(state, &hex).into_stack(state)
    })?;
    Ok(())
}

fn register_color_wrap_methods(state: &mut LuaState, t_ref: ColorTableRef) -> LuaResult<()> {
    table_set_rust_fn_static(state, t_ref, "WrapTextInColorCode", |state| {
        let this = stack_val(state, 1);
        let text = match stack_val(state, 2) {
            value @ Val::Num(_) => value.to_string(),
            _ => String::from_stack(state, 2)?,
        };
        let (r, g, b) = color_rgb(state, this);
        let wrapped = format!("|c{}{}|r", hex_from_rgb(r, g, b), text);
        create_string(state, &wrapped).into_stack(state)
    })?;
    table_set_rust_fn_static(state, t_ref, "GenerateHexColorMarkup", |state| {
        let this = stack_val(state, 1);
        let (r, g, b) = color_rgb(state, this);
        let marked = format!("|c{}", hex_from_rgb(r, g, b));
        create_string(state, &marked).into_stack(state)
    })?;
    Ok(())
}

fn register_color_methods(state: &mut LuaState, t_ref: ColorTableRef) -> LuaResult<()> {
    register_color_access_methods(state, t_ref)?;
    register_color_byte_methods(state, t_ref)?;
    register_color_equality_methods(state, t_ref)?;
    register_color_hex_methods(state, t_ref)?;
    register_color_wrap_methods(state, t_ref)
}

fn register_color_equality_methods(state: &mut LuaState, t_ref: ColorTableRef) -> LuaResult<()> {
    table_set_rust_fn_static(state, t_ref, "IsRGBEqualTo", |state| {
        let this = stack_val(state, 1);
        let other = stack_val(state, 2);
        let (r, g, b) = color_rgb(state, this);
        let (other_r, other_g, other_b) = color_rgb(state, other);
        (r == other_r && g == other_g && b == other_b).into_stack(state)
    })?;
    table_set_rust_fn_static(state, t_ref, "IsEqualTo", |state| {
        let this = stack_val(state, 1);
        let other = stack_val(state, 2);
        let (r, g, b) = color_rgb(state, this);
        let (other_r, other_g, other_b) = color_rgb(state, other);
        let a = color_channel(state, this, "a", 1.0);
        let other_a = color_channel(state, other, "a", 1.0);
        (r == other_r && g == other_g && b == other_b && a == other_a).into_stack(state)
    })?;
    Ok(())
}

/// Build a rilua color table {r, g, b, a} with GetRGB/GetRGBA/GenerateHexColor/WrapTextInColorCode.
pub fn make_rilua_color_table(
    state: &mut LuaState,
    r: f64,
    g: f64,
    b: f64,
    a: f64,
) -> LuaResult<Val> {
    let t = create_table(state);
    table_set(state, t, "r", Val::Num(r));
    table_set(state, t, "g", Val::Num(g));
    table_set(state, t, "b", Val::Num(b));
    table_set(state, t, "a", Val::Num(a));
    let Val::Table(t_ref) = t else { unreachable!() };
    register_color_methods(state, t_ref)?;
    Ok(t)
}
