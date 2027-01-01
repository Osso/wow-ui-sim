#[cfg(any(feature = "client-wrath", modern_retail_api))]
use rilua::LuaResult;
#[cfg(any(feature = "client-wrath", modern_retail_api))]
use rilua::vm::state::LuaState;

pub const LEGACY_CONTAINER_GLOBALS: &[(&str, rilua::RustFn)] = &[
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

#[cfg(modern_retail_api)]
pub fn has_key(state: &mut LuaState) -> LuaResult<u32> {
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
pub fn get_container_item_quest_info(state: &mut LuaState) -> LuaResult<u32> {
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
