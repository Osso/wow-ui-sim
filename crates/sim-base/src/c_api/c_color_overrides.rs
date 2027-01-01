//! Retail and WoW Forever color-override state exposed through C_ColorOverrides.

use super::c_ui_color::channels_from_packed_color;
use crate::lua_api::methods::registry_table_or_create;
use crate::lua_api::methods::table_get;
use crate::lua_api::methods::table_get_static;
use rilua::Val;
use rilua::vm::state::LuaState;

pub const REGISTRY_KEY: &str = "__wow_color_overrides";
pub const OVERRIDE_TYPE_COUNT: u8 = 8;
pub const MAX_OVERRIDE_TYPE: u8 = OVERRIDE_TYPE_COUNT - 1;
pub const MAX_ITEM_QUALITY: u8 = 8;

pub fn resolve_color_override_rgb_for_quality(
    state: &mut LuaState,
    quality: u8,
) -> Option<(f64, f64, f64)> {
    let override_type = (quality < OVERRIDE_TYPE_COUNT).then_some(quality)?;
    let record = read_override_record(state, override_type);
    let packed_color = record_packed_color(state, record)?;
    let [red, green, blue, _alpha] = channels_from_packed_color(packed_color);
    Some((red, green, blue))
}

/// VERIFIED: Retail 70688 and Forever 70707 item-quality provider remap.
/// The word and text are separate fields; nil text is not a missing record.
pub fn read_item_quality_override(state: &mut LuaState, quality: i32) -> Option<(u32, Val)> {
    if !(0..=i32::from(MAX_ITEM_QUALITY)).contains(&quality) {
        return None;
    }
    let record = read_override_record(state, (quality as u8).min(MAX_OVERRIDE_TYPE));
    let packed_color = record_packed_color(state, record)?;
    Some((packed_color, table_get_static(state, record, "colorString")))
}

pub fn read_override_record(state: &mut LuaState, override_type: u8) -> Val {
    let overrides = registry_table_or_create(state, REGISTRY_KEY);
    table_get(state, overrides, &override_type.to_string())
}

pub fn record_packed_color(state: &mut LuaState, record: Val) -> Option<u32> {
    let Val::Num(packed_color) = table_get_static(state, record, "packedColor") else {
        return None;
    };
    (packed_color >= 0.0 && packed_color <= f64::from(u32::MAX)).then_some(packed_color as u32)
}
