//! `C_Item.RequestLoadItemDataByID(itemInfo)` over the simulator item catalog.
//!
//! Retail ItemDocumentation.lua:1673 and Forever :1710 declare the request;
//! the `ITEM_DATA_LOAD_RESULT(itemID, success)` event that Blizzard_ObjectAPI
//! `AsyncCallbackSystem.lua` listens for is declared `SynchronousEvent = true`.
//! The Classic `Blizzard_ObjectAPI/Classic/Item.lua:257` listens for the same event. VERIFIED on
//! Mists and Retail (clean room answer 113, item 14): this request sends no
//! `GET_ITEM_INFO_RECEIVED`.
//! INFERRED R88g9 (native evidence pending): the item table of the client is the only item
//! cache, so the result fires during the call and `success` reports whether the item has an
//! `ItemSparse` row. An item with only an `Item` row gives false.

use crate::lua_api::methods::borrow_state;
use crate::lua_bridge::stack_val;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val, runtime_error};

pub(super) fn request_load_item_data_by_id(state: &mut LuaState) -> LuaResult<u32> {
    let value = rilua::table_security::unwrap_secret(state, stack_val(state, 1))?;
    let item_id = super::parse_item_id_key(state, value)
        .ok_or_else(|| runtime_error("C_Item.RequestLoadItemDataByID: expected itemInfo"))?;
    let success = borrow_state(state)?.item_info(item_id).is_some();
    crate::lua_api::globals::state_backed_queries::dispatch_event_now(
        state,
        "ITEM_DATA_LOAD_RESULT",
        &[Val::Num(f64::from(item_id)), Val::Bool(success)],
    )?;
    Ok(0)
}

/// INFERRED location request uses the same resident-cache completion as the ID request.
pub(super) fn request_location_data(state: &mut LuaState) -> LuaResult<u32> {
    let location = rilua::table_security::unwrap_secret(state, stack_val(state, 1))?;
    let slot = crate::c_api::item_location::read_numeric_item_slot(state, location)
        .ok_or_else(|| runtime_error("C_Item.RequestLoadItemData: expected itemLocation"))?;
    let result = {
        let sim = crate::lua_api::methods::borrow_state(state)?;
        slot.item_id(&sim)
            .map(|id| (id, sim.item_info(id).is_some()))
    };
    if let Some((id, success)) = result {
        crate::lua_api::globals::state_backed_queries::dispatch_event_now(
            state,
            "ITEM_DATA_LOAD_RESULT",
            &[Val::Num(f64::from(id)), Val::Bool(success)],
        )?;
    }
    Ok(0)
}
