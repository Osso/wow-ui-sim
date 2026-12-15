//! Color tables — make_rilua_color_table, named color globals, RAID_CLASS_COLORS,
//! C_ClassColor, and tooltip / item-quality / class-name / icon-list stubs.

use crate::lua_api::globals::strings::string_data::game_enums::ITEM_QUALITY_COLORS_DATA;
use crate::lua_api::methods::{create_string, create_table, table_get, table_set, table_set_num};
use crate::lua_bridge::table_set_rust_fn_static;
use crate::lua_bridge::{FromStack, IntoStack, stack_val};
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val};

use super::set_global_val;

type ColorTableRef = rilua::vm::gc::arena::GcRef<rilua::vm::table::Table>;

// ── Data ─────────────────────────────────────────────────────────────────────

pub(super) const NAMED_COLOR_GLOBALS: &[(&'static str, (f64, f64, f64, f64))] = &[
    (
        "PLAYER_FACTION_COLOR_HORDE",
        (0.90196, 0.05098, 0.07059, 1.0),
    ),
    (
        "PLAYER_FACTION_COLOR_ALLIANCE",
        (0.29412, 0.33333, 0.91373, 1.0),
    ),
    // Shared simulator palette: retained Mists 5.5.4.70268 GlobalColor rows 86–89,
    // literal AARRGGBB; current Retail native RGB parity is unproved.
    (
        "ADVENTURES_COMBAT_LOG_GREY",
        (185.0 / 255.0, 185.0 / 255.0, 185.0 / 255.0, 1.0),
    ), // 0xffb9b9b9
    (
        "ADVENTURES_COMBAT_LOG_BLUE",
        (78.0 / 255.0, 173.0 / 255.0, 215.0 / 255.0, 1.0),
    ), // 0xff4eadd7
    (
        "ADVENTURES_COMBAT_LOG_ORANGE",
        (198.0 / 255.0, 100.0 / 255.0, 75.0 / 255.0, 1.0),
    ), // 0xffc6644b
    (
        "ADVENTURES_COMBAT_LOG_YELLOW",
        (1.0, 210.0 / 255.0, 0.0, 1.0),
    ), // 0xffffd200
    ("NORMAL_FONT_COLOR", (1.0, 0.82, 0.0, 1.0)),
    ("HIGHLIGHT_FONT_COLOR", (1.0, 1.0, 1.0, 1.0)),
    ("RED_FONT_COLOR", (1.0, 0.1, 0.1, 1.0)),
    ("GREEN_FONT_COLOR", (0.1, 1.0, 0.1, 1.0)),
    ("GRAY_FONT_COLOR", (0.5, 0.5, 0.5, 1.0)),
    ("PASSIVE_SPELL_FONT_COLOR", (0.5, 0.5, 0.5, 1.0)),
    ("BLACK_FONT_COLOR", (0.0, 0.0, 0.0, 1.0)),
    ("YELLOW_FONT_COLOR", (1.0, 1.0, 0.0, 1.0)),
    ("LIGHTYELLOW_FONT_COLOR", (1.0, 1.0, 0.6, 1.0)),
    ("UNIT_LEVEL_NON_ATTACKABLE", (1.0, 1.0, 0.0, 1.0)),
    ("ORANGE_FONT_COLOR", (1.0, 0.5, 0.25, 1.0)),
    ("WHITE_FONT_COLOR", (1.0, 1.0, 1.0, 1.0)),
    ("DISABLED_FONT_COLOR", (0.5, 0.5, 0.5, 1.0)),
    ("HEIRLOOM_BLUE_COLOR", (0.0, 0.8, 1.0, 1.0)),
    ("DIM_RED_FONT_COLOR", (0.8, 0.1, 0.1, 1.0)),
    ("LIGHTBLUE_FONT_COLOR", (0.51176, 0.77255, 1.0, 1.0)),
    ("HIGHLIGHT_LIGHT_BLUE", (0.51176, 0.77255, 1.0, 1.0)),
    ("FRIENDS_BNET_BACKGROUND_COLOR", (0.0, 0.694, 0.941, 0.05)),
    ("FRIENDS_WOW_NAME_COLOR", (0.996, 0.882, 0.361, 1.0)),
    ("FRIENDS_WOW_BACKGROUND_COLOR", (1.0, 0.824, 0.0, 0.05)),
    ("FRIENDS_GRAY_COLOR", (0.486, 0.518, 0.541, 1.0)),
    (
        "FRIENDS_OFFLINE_BACKGROUND_COLOR",
        (0.588, 0.588, 0.588, 0.05),
    ),
    ("ACTIONBAR_HOTKEY_FONT_COLOR", (0.6, 0.6, 0.6, 1.0)),
    ("FACTION_RED_COLOR", (0.8, 0.13, 0.13, 1.0)),
    ("FACTION_ORANGE_COLOR", (0.93, 0.53, 0.13, 1.0)),
    ("FACTION_YELLOW_COLOR", (0.8, 0.73, 0.13, 1.0)),
    ("FACTION_GREEN_COLOR", (0.13, 0.8, 0.13, 1.0)),
    (
        "OBJECTIVE_TRACKER_BLOCK_HEADER_COLOR",
        (1.0, 0.82, 0.0, 1.0),
    ),
    ("PANEL_BACKGROUND_COLOR", (0.15, 0.15, 0.15, 1.0)),
    ("EDIT_MODE_GRID_LINE_COLOR", (1.0, 1.0, 1.0, 0.3)),
    ("EDIT_MODE_GRID_CENTER_LINE_COLOR", (0.0, 0.8, 1.0, 0.6)),
    ("DEBUFF_TYPE_CURSE_COLOR", (0.6, 0.0, 1.0, 1.0)),
    ("DEBUFF_TYPE_DISEASE_COLOR", (0.6, 0.4, 0.0, 1.0)),
    ("DEBUFF_TYPE_MAGIC_COLOR", (0.2, 0.6, 1.0, 1.0)),
    ("DEBUFF_TYPE_POISON_COLOR", (0.0, 0.6, 0.0, 1.0)),
    ("DEBUFF_TYPE_BLEED_COLOR", (1.0, 0.0, 0.0, 1.0)),
    ("DEBUFF_TYPE_NONE_COLOR", (1.0, 1.0, 1.0, 0.0)),
];

fn classic_castbar_colors() -> &'static [(&'static str, (f64, f64, f64, f64))] {
    use crate::client_profile::{ACTIVE, ClientProfile};
    match ACTIVE {
        ClientProfile::Mists | ClientProfile::Era | ClientProfile::Anniversary => {
            CLASSIC_CASTBAR_COLORS
        }
        _ => &[],
    }
}

const CLASSIC_CASTBAR_COLORS: &[(&str, (f64, f64, f64, f64))] = &[
    // Mists 5.5.4.70268 GlobalColor rows 395–398, literal AARRGGBB.
    // Preserve encoded alpha 0; native GetRGBA parity remains unproven.
    ("CASTBAR_CLASSIC_YELLOW", (1.0, 179.0 / 255.0, 0.0, 0.0)), // 0x00ffb300
    ("CASTBAR_CLASSIC_GREEN", (0.0, 1.0, 0.0, 0.0)),            // 0x0000ff00
    (
        "CASTBAR_CLASSIC_GRAY",
        (179.0 / 255.0, 179.0 / 255.0, 179.0 / 255.0, 0.0),
    ), // 0x00b3b3b3
    ("CASTBAR_CLASSIC_RED", (1.0, 0.0, 0.0, 0.0)),              // 0x00ff0000
];

const DEBUFF_TYPE_COLORS_DATA: &[(&str, (f64, f64, f64, f64))] = &[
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
        Val::Nil => Val::Num(1.0),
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

fn register_color_format_methods(state: &mut LuaState, t_ref: ColorTableRef) -> LuaResult<()> {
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
    register_color_equality_methods(state, t_ref)?;
    register_color_format_methods(state, t_ref)?;
    Ok(())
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

fn create_color_factory(state: &mut LuaState) -> LuaResult<u32> {
    // VERIFIED (clean-room Q5): CreateColor stores channels as given
    // (nil kept) with alpha `a or 1`, matching Lua Color.lua SetRGBA.
    let color = create_table(state);
    for (index, key) in [(1, "r"), (2, "g"), (3, "b")].iter() {
        table_set(state, color, key, stack_val(state, *index));
    }
    let alpha = match stack_val(state, 4) {
        Val::Nil => Val::Num(1.0),
        value => value,
    };
    table_set(state, color, "a", alpha);
    let Val::Table(t_ref) = color else {
        return Err(rilua::runtime_error("CreateColor table allocation failed"));
    };
    register_color_methods(state, t_ref)?;
    state.push(color);
    Ok(1)
}

/// Register the modeled `CreateColor` factory global.
///
/// VERIFIED (Q5): no native global exists; the factory is pure Lua in
/// `Blizzard_SharedXMLBase/Color.lua`, which overwrites this global when the
/// addon loads. The modeled factory only serves pre-load simulator callers.
/// Wrath has no cache provider (UNKNOWN) and keeps the retired Lua fallback
/// behaviour through this same factory.
pub fn register_create_color_factory(lua: &mut rilua::Lua) -> LuaResult<()> {
    let state = lua.state_mut();
    table_set_rust_fn_static(state, state.global, "CreateColor", create_color_factory)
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

// ── Registration helpers ──────────────────────────────────────────────────────

pub fn register_rilua_tooltip_colors(lua: &mut rilua::Lua) -> LuaResult<()> {
    // TODO: pull exact constants from string_data::TOOLTIP_DEFAULT_COLOR
    let state = lua.state_mut();
    let color = make_rilua_color_table(state, 1.0, 0.9, 0.0, 1.0)?;
    set_global_val(state, "TOOLTIP_DEFAULT_COLOR", color);
    let bg = make_rilua_color_table(state, 0.09, 0.09, 0.19, 1.0)?;
    set_global_val(state, "TOOLTIP_DEFAULT_BACKGROUND_COLOR", bg);
    Ok(())
}

pub fn register_rilua_item_quality_colors(lua: &mut rilua::Lua) -> LuaResult<()> {
    let state = lua.state_mut();
    let t = create_table(state);
    let Val::Table(table_ref) = t else {
        unreachable!("create_table must return table");
    };
    for (quality, r, g, b, hex) in ITEM_QUALITY_COLORS_DATA {
        let entry = make_item_quality_color_entry(state, *r, *g, *b, hex)?;
        table_set_num(state, table_ref, f64::from(*quality), entry);
    }
    set_global_val(state, "ITEM_QUALITY_COLORS", t);
    Ok(())
}

fn make_item_quality_color_entry(
    state: &mut LuaState,
    r: f64,
    g: f64,
    b: f64,
    hex: &str,
) -> LuaResult<Val> {
    let entry = create_table(state);
    table_set(state, entry, "r", Val::Num(r));
    table_set(state, entry, "g", Val::Num(g));
    table_set(state, entry, "b", Val::Num(b));
    let hex_markup = create_string(state, &format!("|c{hex}"));
    table_set(state, entry, "hex", hex_markup);
    let color = make_rilua_color_table(state, r, g, b, 1.0)?;
    table_set(state, entry, "color", color);
    Ok(entry)
}

pub fn register_rilua_class_name_tables(lua: &mut rilua::Lua) -> LuaResult<()> {
    // TODO: iterate CLASS_NAMES_DATA from string_data
    let state = lua.state_mut();
    let male = create_table(state);
    let female = create_table(state);
    set_global_val(state, "LOCALIZED_CLASS_NAMES_MALE", male);
    set_global_val(state, "LOCALIZED_CLASS_NAMES_FEMALE", female);
    Ok(())
}

pub fn register_rilua_icon_list(lua: &mut rilua::Lua) -> LuaResult<()> {
    // TODO: iterate ICON_LIST_DATA from string_data
    let state = lua.state_mut();
    let t = create_table(state);
    set_global_val(state, "ICON_LIST", t);
    Ok(())
}

fn build_debuff_type_colors(lua: &mut rilua::Lua) -> LuaResult<Val> {
    let state = lua.state_mut();
    let debuff_type_colors = create_table(state);
    for &(debuff_type, (r, g, b, a)) in DEBUFF_TYPE_COLORS_DATA {
        let color = make_rilua_color_table(state, r, g, b, a)?;
        table_set(state, debuff_type_colors, debuff_type, color);
    }
    Ok(debuff_type_colors)
}

pub fn register_rilua_color_globals(lua: &mut rilua::Lua) -> LuaResult<()> {
    let state = lua.state_mut();
    for &(name, (r, g, b, a)) in NAMED_COLOR_GLOBALS.iter().chain(classic_castbar_colors()) {
        let color = make_rilua_color_table(state, r, g, b, a)?;
        set_global_val(state, name, color);
    }
    let raid_class_colors = crate::c_api::c_class_color::build_cache(lua.state_mut())?;
    set_global_val(lua.state_mut(), "RAID_CLASS_COLORS", raid_class_colors);
    let debuff_type_colors = build_debuff_type_colors(lua)?;
    set_global_val(lua.state_mut(), "DebuffTypeColor", debuff_type_colors);
    let c_class_color = crate::c_api::c_class_color::build_namespace(lua.state_mut())?;
    set_global_val(lua.state_mut(), "C_ClassColor", c_class_color);
    Ok(())
}

/// Register all color globals and color-related namespaces.
pub fn register_all(lua: &mut rilua::Lua) -> LuaResult<()> {
    register_create_color_factory(lua)?;
    register_rilua_tooltip_colors(lua)?;
    register_rilua_item_quality_colors(lua)?;
    register_rilua_class_name_tables(lua)?;
    register_rilua_icon_list(lua)?;
    register_rilua_color_globals(lua)?;
    Ok(())
}
