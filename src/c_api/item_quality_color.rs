//! Item quality colors resolve the current named Lua color globals.

use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::global_colors::global_color_rgb;
use crate::lua_api::methods::create_string;
use crate::lua_bridge::{FromStack, IntoStack, table_set_rust_fn_static};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};
use sim_data_profile::global_colors_retail::RETAIL_GLOBAL_COLORS;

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
    if matches!(ACTIVE, ClientProfile::Retail | ClientProfile::WowForever) {
        return publish_packed_quality(state, quality);
    }
    if ACTIVE != ClientProfile::Ptr {
        return publish_classic_quality(state, quality);
    }
    let (r, g, b) = named_quality_color(state, quality).unwrap_or(FALLBACK_RGB);
    // Wrath `UIParent.lua` stores this return and concatenates it before item names, so it
    // is a complete colour escape.
    let escape = if ACTIVE == ClientProfile::Wrath {
        "|c"
    } else {
        ""
    };
    let hex = create_string(state, &format!("{escape}{}", rgb_hex(r, g, b)));
    (r, g, b, hex).into_stack(state)
}

/// Classic clients colour qualities natively, but the simulator synthesizes
/// their named colour globals as white, so read the GlobalColor rows of those
/// names. INFERRED: the classic values equal the Retail rows.
fn publish_classic_quality(state: &mut LuaState, quality: i32) -> LuaResult<u32> {
    let packed = global_color_row(quality).unwrap_or(FALLBACK_PACKED);
    let [r, g, b, _] = super::c_ui_color::channels_from_packed_color(packed);
    let hex = create_string(state, &format!("{packed:08x}"));
    (r, g, b, hex).into_stack(state)
}

fn global_color_row(quality: i32) -> Option<u32> {
    let name = COLOR_NAMES.get(usize::try_from(quality).ok()?)?;
    let row = RETAIL_GLOBAL_COLORS
        .iter()
        .find(|row| row.base_tag == *name)?;
    Some(row.packed_color)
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
    let [r, g, b] = [r, g, b].map(|channel| (channel * 255.0).round() as u8);
    let packed = u32::from_be_bytes([255, r, g, b]);
    (packed, create_string(state, &format!("{packed:08x}")))
}

fn rgb_hex(r: f64, g: f64, b: f64) -> String {
    format!(
        "ff{:02x}{:02x}{:02x}",
        (r * 255.0) as u8,
        (g * 255.0) as u8,
        (b * 255.0) as u8
    )
}

/// The named global is read through the Lua global index, so the simulator's
/// synthesized colour constants are visible to the consumer.
fn named_quality_color(state: &mut LuaState, quality: i32) -> Option<(f64, f64, f64)> {
    let name = COLOR_NAMES.get(quality as usize)?;
    global_color_rgb(state, name)
}
