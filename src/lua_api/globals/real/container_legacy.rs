//! Legacy container globals.
//!
//! These plain globals mirror `C_Container` query methods. Register them from
//! the Lua globals layer so `c_api::item_spell` owns only C_* namespaces.

use crate::lua_bridge::table_set_rust_fn_static;
use rilua::LuaResult;
use rilua::vm::state::LuaState;
use sim_items::lua_api::globals::real::container_legacy::LEGACY_CONTAINER_GLOBALS;
#[cfg(feature = "client-wrath")]
use sim_items::lua_api::globals::real::container_legacy::get_container_item_quest_info;
#[cfg(modern_retail_api)]
use sim_items::lua_api::globals::real::container_legacy::has_key;

pub(crate) fn register_legacy_container_globals(state: &mut LuaState) -> LuaResult<()> {
    for &(name, rust_fn) in LEGACY_CONTAINER_GLOBALS {
        table_set_rust_fn_static(state, state.global, name, rust_fn)?;
    }
    #[cfg(feature = "client-wrath")]
    table_set_rust_fn_static(
        state,
        state.global,
        "GetContainerItemQuestInfo",
        get_container_item_quest_info,
    )?;
    #[cfg(feature = "client-wrath")]
    register_item_commands(state)?;
    #[cfg(modern_retail_api)]
    table_set_rust_fn_static(state, state.global, "HasKey", has_key)?;
    Ok(())
}

/// `/use`, `/equip` and the secure `item` action call them:
/// `FrameXML/ChatFrame.lua:850,1009,1089,1099` and `SecureTemplates.lua:358`.
#[cfg(feature = "client-wrath")]
fn register_item_commands(state: &mut LuaState) -> LuaResult<()> {
    use crate::c_api::item_spell::{c_item_is_equipped_item, equip_item_by_name, use_item_by_name};
    table_set_rust_fn_static(
        state,
        state.global,
        "IsEquippedItem",
        c_item_is_equipped_item,
    )?;
    table_set_rust_fn_static(state, state.global, "UseItemByName", use_item_by_name)?;
    table_set_rust_fn_static(state, state.global, "EquipItemByName", equip_item_by_name)
}
