use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::globals::strings::string_data::game_enums::ITEM_QUALITY_COLORS_DATA;
use crate::lua_api::methods::create_string;
use crate::lua_bridge::{FromStack, IntoStack, table_set_rust_fn_static};
use rilua::LuaResult;
use rilua::vm::state::LuaState;
pub(crate) use sim_base::c_api::item_quality_color::quality_record;

pub fn register(state: &mut LuaState) -> LuaResult<()> {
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
    if ACTIVE == ClientProfile::Wrath {
        return publish_wrath_quality(state, quality);
    }
    publish_quality(state, quality)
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

// VERIFIED (answer 177, Retail 70688 and Mists 70631): the override record first,
// then the row; quality 8 uses override 7. UNKNOWN whether Mists installs an
// override. INFERRED for Era, Anniversary and Forever.
fn publish_quality(state: &mut LuaState, quality: i32) -> LuaResult<u32> {
    let (packed, text) = quality_record(state, quality);
    // INFERRED public result; the packed arithmetic itself is VERIFIED.
    let [r, g, b, _] = super::c_ui_color::channels_from_packed_color(packed);
    (r, g, b, text).into_stack(state)
}
