//! `C_Item.PickupItem` places an item ID on the native ActionBar cursor
//! (mode 6), per WM44-A and its WM46 erratum.

use crate::c_api::cursor_return;
use crate::lua_api::globals::real::cursor_model;
use crate::lua_api::state::CursorInfo;
use crate::lua_bridge::stack_val;
#[cfg(modern_retail_api)]
use crate::lua_bridge::{FromStack, table_set_rust_fn_static};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, runtime_error};

pub(super) fn pickup_item(state: &mut LuaState) -> LuaResult<u32> {
    let value = rilua::table_security::unwrap_secret(state, stack_val(state, 1))?;
    let item = super::parse_item_id_key(state, value)
        .ok_or_else(|| runtime_error("C_Item.PickupItem: expected itemInfo"))?;
    if item == 0 {
        cursor_return::return_then(state, cursor_model::clear)?;
    } else {
        cursor_model::place(state, CursorInfo::ActionBar { item_id: item })?;
    }
    Ok(0)
}

#[cfg(modern_retail_api)]
pub(super) fn register_virtual_item(state: &mut LuaState) -> LuaResult<()> {
    let globals = state.global;
    table_set_rust_fn_static(
        state,
        globals,
        "SetCursorVirtualItem",
        set_cursor_virtual_item,
    )
}

/// `SetCursorVirtualItem(itemInfo, cursorType)` shows an item that is in no inventory slot.
/// VERIFIED (clean-room answer 508): item ID zero changes nothing.
/// INFERRED: a cursor type with a payload of its own changes nothing.
#[cfg(modern_retail_api)]
fn set_cursor_virtual_item(state: &mut LuaState) -> LuaResult<u32> {
    let value = rilua::table_security::unwrap_secret(state, stack_val(state, 1))?;
    let item_id = super::parse_item_id_key(state, value)
        .ok_or_else(|| runtime_error("SetCursorVirtualItem: expected itemInfo"))?;
    let mode = u8::try_from(u32::from_stack(state, 2)?).unwrap_or(0);
    if item_id != 0 && cursor_model::is_virtual_item_mode(mode) {
        cursor_model::place(state, CursorInfo::VirtualItem { item_id, mode })?;
    }
    Ok(0)
}
