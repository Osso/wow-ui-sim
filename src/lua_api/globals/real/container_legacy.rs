//! Legacy container globals.
//!
//! These plain globals mirror `C_Container` query methods. Register them from
//! the Lua globals layer so `c_api::item_spell` owns only C_* namespaces.

use crate::lua_bridge::table_set_rust_fn_static;
use rilua::LuaResult;
use rilua::vm::state::LuaState;

const LEGACY_CONTAINER_GLOBALS: &[(&str, rilua::RustFn)] = &[
    (
        "GetContainerNumSlots",
        crate::c_api::item_spell::c_container_get_num_slots,
    ),
    (
        "GetContainerItemID",
        crate::c_api::item_spell::c_container_get_item_id,
    ),
    (
        "GetContainerItemLink",
        crate::c_api::item_spell::c_container_get_item_link,
    ),
];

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

#[cfg(modern_retail_api)]
fn has_key(state: &mut LuaState) -> LuaResult<u32> {
    // Forever BagIndex.Keyring is -1; Retail has no keyring items. Membership, not item-name guessing,
    // defines a key in the simulator's modeled keyring inventory.
    const KEYRING_CONTAINER: i32 = -1;
    let has_key = crate::lua_api::methods::borrow_state(state)?
        .bag_items
        .iter()
        .any(|(&(bag, slot), item)| {
            bag == KEYRING_CONTAINER && slot > 0 && item.item_id != 0 && item.stack_count > 0
        });
    state.push(rilua::Val::Bool(has_key));
    Ok(1)
}

#[cfg(feature = "client-wrath")]
fn get_container_item_quest_info(state: &mut LuaState) -> LuaResult<u32> {
    let (metadata, is_active) = crate::c_api::container_quest::read_item_quest_info(state)?;
    state.push(rilua::Val::Bool(metadata.is_quest_item));
    state.push(
        metadata
            .quest_id
            .map_or(rilua::Val::Nil, |id| rilua::Val::Num(f64::from(id))),
    );
    state.push(rilua::Val::Bool(is_active));
    Ok(3)
}
