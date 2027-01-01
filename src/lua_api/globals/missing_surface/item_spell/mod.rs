pub(crate) use crate::c_api::item_spell::c_item_get_item_info;
pub(super) use crate::c_api::item_spell::current_item_upgrade_location;
pub(crate) use crate::c_api::item_spell::item_class_name;
pub(crate) use crate::c_api::item_spell::parse_item_guid;

use rilua::LuaResult;
use rilua::vm::state::LuaState;

pub(super) fn register_item_and_spell_surfaces(state: &mut LuaState) -> LuaResult<()> {
    crate::c_api::item_spell::register_item_and_spell_surfaces(state)
}
