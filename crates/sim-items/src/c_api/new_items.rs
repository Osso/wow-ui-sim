use crate::lua_api::methods::{borrow_state, borrow_state_mut};
use crate::lua_bridge::{FromStack, table_set_rust_fn_static};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};
pub(crate) use sim_base::c_api::new_items::publish_bag_receipt;
pub(crate) use sim_base::c_api::new_items::publish_bag_receipts;
pub(crate) use sim_base::c_api::new_items::publish_bag_updates;

pub fn register(state: &mut LuaState) -> LuaResult<()> {
    let namespace = super::ensure_namespace(state, "C_NewItems")?;
    table_set_rust_fn_static(state, namespace, "IsNewItem", is_new_item)?;
    table_set_rust_fn_static(state, namespace, "RemoveNewItem", remove_new_item)?;
    table_set_rust_fn_static(state, namespace, "ClearAll", clear_all)
}

fn read_slot(state: &mut LuaState) -> LuaResult<(i32, i32)> {
    Ok((i32::from_stack(state, 1)?, i32::from_stack(state, 2)?))
}

fn is_new_item(state: &mut LuaState) -> LuaResult<u32> {
    let slot = read_slot(state)?;
    let is_new = borrow_state(state)?.inventory().is_new_item(slot);
    state.push(Val::Bool(is_new));
    Ok(1)
}

fn remove_new_item(state: &mut LuaState) -> LuaResult<u32> {
    let slot = read_slot(state)?;
    borrow_state_mut(state)?
        .inventory_mut()
        .remove_new_item(slot);
    Ok(0)
}

fn clear_all(state: &mut LuaState) -> LuaResult<u32> {
    borrow_state_mut(state)?.inventory_mut().clear_new_items();
    Ok(0)
}
