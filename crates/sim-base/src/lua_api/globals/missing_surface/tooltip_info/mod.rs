pub mod builders;
pub mod spell;
pub mod unit;
use crate::lua_api::methods::table_get;
use crate::lua_api::methods::val_to_string;
use rilua::Val;
use rilua::vm::state::LuaState;
pub(crate) use unit::unit_guid;

/// The registry name of the `C_TooltipInfo` table: the `GameTooltip` methods of clients without
/// that global use it too.
pub const TOOLTIP_GETTERS: &str = "__wow_tooltip_getters";

/// The item ID of an item or toy payload.
pub fn shown_item_id(state: &mut LuaState, tooltip: Val) -> Option<u32> {
    let Val::Num(kind) = table_get(state, tooltip, "type") else {
        return None;
    };
    let is_item = kind == super::TOOLTIP_TYPE_ITEM || kind == spell::TOOLTIP_TYPE_TOY;
    match table_get(state, tooltip, "id") {
        Val::Num(id) if is_item && id > 0.0 => Some(id as u32),
        _ => None,
    }
}

pub fn uses_stance_spell_content() -> bool {
    use crate::client_profile::ACTIVE;
    ACTIVE.shares_retail_12_api()
}

/// Pinned global string value, or `None` when the global is absent.
pub fn global_text(state: &mut LuaState, key: &str) -> Option<String> {
    let value = crate::c_api::global_val(state, key);
    val_to_string(state, value)
}
