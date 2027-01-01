//! Item quality colors: the override record, then the GlobalColor row of the quality.
//! Native code reads no Lua color global for them (answer 177).

use super::c_color_overrides::read_item_quality_override;
use crate::lua_api::global_colors::client_color_argb;
use crate::lua_api::methods::create_string;
use rilua::Val;
use rilua::vm::state::LuaState;
use sim_data_profile::global_color_rows::QUALITY_COLOR_TAGS;

/// Opaque magenta for an unusable quality, as the native function returns.
const FALLBACK_PACKED: u32 = 0xffff00ff;

/// Packed word and text of a quality; `GetItemQualityColor` and `|cnIQ<n>:`
/// read the same record.
pub fn quality_record(state: &mut LuaState, quality: i32) -> (u32, Val) {
    read_item_quality_override(state, quality).unwrap_or_else(|| row_quality_record(state, quality))
}

fn row_quality_record(state: &mut LuaState, quality: i32) -> (u32, Val) {
    let packed = usize::try_from(quality)
        .ok()
        .and_then(|index| QUALITY_COLOR_TAGS.get(index))
        .and_then(|tag| client_color_argb(state, tag))
        .unwrap_or(FALLBACK_PACKED);
    // The native text formatting of a row remains unverified.
    (packed, create_string(state, &format!("{packed:08x}")))
}
