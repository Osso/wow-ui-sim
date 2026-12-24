//! Item quality colors resolve the current named Lua color globals.

use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::global_colors::global_color_rgb;
use crate::lua_api::globals::strings::string_data::game_enums::ITEM_QUALITY_COLORS_DATA;
use crate::lua_api::methods::create_string;
use crate::lua_bridge::{FromStack, IntoStack, table_set_rust_fn_static};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

const COLOR_NAMES: [&str; 9] = [
    "ITEM_POOR_COLOR",
    "ITEM_STANDARD_COLOR",
    "ITEM_GOOD_COLOR",
    "ITEM_SUPERIOR_COLOR",
    "ITEM_EPIC_COLOR",
    "ITEM_LEGENDARY_COLOR",
    "ITEM_ARTIFACT_COLOR",
    "ITEM_SCALING_STAT_COLOR",
    "ITEM_WOW_TOKEN_COLOR",
];

/// Opaque magenta for an unusable quality, as the native function returns.
const FALLBACK_RGB: (f64, f64, f64) = (1.0, 0.0, 1.0);
const FALLBACK_PACKED: u32 = 0xffff00ff;

pub(crate) fn register(state: &mut LuaState) -> LuaResult<()> {
    if ACTIVE.has_legacy_item_globals() {
        table_set_rust_fn_static(state, state.global, "GetItemQualityColor", get_color)?;
    }
    if ACTIVE != ClientProfile::Wrath {
        let item = super::helpers::ensure_namespace(state, "C_Item")?;
        table_set_rust_fn_static(state, item, "GetItemQualityColor", get_color)?;
    }
    Ok(())
}

fn get_color(state: &mut LuaState) -> LuaResult<u32> {
    let quality = i32::from_stack(state, 1)?;
    if ACTIVE.shares_retail_12_api() {
        return publish_packed_quality(state, quality);
    }
    if ACTIVE == ClientProfile::Wrath {
        return publish_wrath_quality(state, quality);
    }
    let (r, g, b) = named_quality_color(state, quality).unwrap_or(FALLBACK_RGB);
    let hex = create_string(state, &format!("{:08x}", packed_rgb(r, g, b)));
    (r, g, b, hex).into_stack(state)
}

/// Wrath has no named colour constant for a quality. `UIParent.lua:102` stores this text and
/// `:583` puts it directly before an item name, so it is a complete colour escape.
fn publish_wrath_quality(state: &mut LuaState, quality: i32) -> LuaResult<u32> {
    let text = ITEM_QUALITY_COLORS_DATA
        .iter()
        .find(|row| row.0 == quality)
        .map_or("ffff00ff", |row| row.4);
    let packed = u32::from_str_radix(text, 16).expect("quality colours are hexadecimal");
    let [r, g, b, _] = super::c_ui_color::channels_from_packed_color(packed);
    let escape = create_string(state, &format!("|c{text}"));
    (r, g, b, escape).into_stack(state)
}

fn publish_packed_quality(state: &mut LuaState, quality: i32) -> LuaResult<u32> {
    let (packed, text) = super::c_color_overrides::read_item_quality_override(state, quality)
        .unwrap_or_else(|| named_quality_record(state, quality));
    // INFERRED public result; the packed arithmetic itself is VERIFIED.
    let [r, g, b, _] = super::c_ui_color::channels_from_packed_color(packed);
    (r, g, b, text).into_stack(state)
}

fn named_quality_record(state: &mut LuaState, quality: i32) -> (u32, Val) {
    // Preserve the simulator's named-global resolver. Native mutable-global
    // semantics and the named resolver's text formatting remain unverified.
    let Some((r, g, b)) = named_quality_color(state, quality) else {
        return (FALLBACK_PACKED, create_string(state, "ffff00ff"));
    };
    let packed = packed_rgb(r, g, b);
    (packed, create_string(state, &format!("{packed:08x}")))
}

fn packed_rgb(r: f64, g: f64, b: f64) -> u32 {
    let [r, g, b] = [r, g, b].map(|channel| (channel * 255.0).round() as u8);
    u32::from_be_bytes([255, r, g, b])
}

/// The named global is read through the Lua global index, so the colour constants that
/// the simulator synthesizes for Retail, PTR and Forever are visible to the consumer.
fn named_quality_color(state: &mut LuaState, quality: i32) -> Option<(f64, f64, f64)> {
    let name = COLOR_NAMES.get(quality as usize)?;
    global_color_rgb(state, name)
}
