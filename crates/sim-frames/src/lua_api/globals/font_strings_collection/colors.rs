use crate::lua_api::globals::strings::string_data::game_enums::ITEM_QUALITY_COLORS_DATA;
use crate::lua_api::methods::create_string;
use crate::lua_api::methods::create_table;
use crate::lua_api::methods::table_set;
use crate::lua_api::methods::table_set_num;
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val};
use sim_base::lua_api::globals::font_strings_collection::colors::DEBUFF_TYPE_COLORS_DATA;
pub use sim_base::lua_api::globals::font_strings_collection::colors::make_rilua_color_table;

use super::set_global_val;

// ── Data ─────────────────────────────────────────────────────────────────────

/// Startup colors of Wrath, which has no GlobalColor table.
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

pub fn build_debuff_type_colors(lua: &mut rilua::Lua) -> LuaResult<Val> {
    let state = lua.state_mut();
    let debuff_type_colors = create_table(state);
    for &(debuff_type, (r, g, b, a)) in DEBUFF_TYPE_COLORS_DATA {
        let color = make_rilua_color_table(state, r, g, b, a)?;
        table_set(state, debuff_type_colors, debuff_type, color);
    }
    Ok(debuff_type_colors)
}

pub fn register_named_color_globals(state: &mut LuaState) -> LuaResult<()> {
    for &(name, (r, g, b, a)) in NAMED_COLOR_GLOBALS {
        let color = make_rilua_color_table(state, r, g, b, a)?;
        set_global_val(state, name, color);
    }
    Ok(())
}
