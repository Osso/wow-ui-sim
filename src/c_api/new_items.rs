//! R88h19: INFERRED newness on bag arrival; native timing is unknown.
//! Existing inventory at startup is not new. Newness belongs to a bag slot
//! until the item is removed or the player acknowledges it.

use crate::lua_api::methods::{borrow_state, borrow_state_mut};
use crate::lua_api::state::{BagItem, SimState};
use crate::lua_bridge::{FromStack, table_set_rust_fn_static};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

impl SimState {
    pub(crate) fn insert_new_bag_item(
        &mut self,
        slot: (i32, i32),
        item: BagItem,
    ) -> Option<BagItem> {
        self.new_bag_items.insert(slot);
        self.bag_items.insert(slot, item)
    }

    pub(crate) fn remove_bag_item(&mut self, slot: (i32, i32)) -> Option<BagItem> {
        self.new_bag_items.remove(&slot);
        self.bag_items.remove(&slot)
    }
}

pub(crate) fn register(state: &mut LuaState) -> LuaResult<()> {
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
    let is_new = {
        let sim = borrow_state(state)?;
        sim.new_bag_items.contains(&slot) && sim.bag_items.contains_key(&slot)
    };
    state.push(Val::Bool(is_new));
    Ok(1)
}

fn remove_new_item(state: &mut LuaState) -> LuaResult<u32> {
    let slot = read_slot(state)?;
    borrow_state_mut(state)?.new_bag_items.remove(&slot);
    Ok(0)
}

fn clear_all(state: &mut LuaState) -> LuaResult<u32> {
    borrow_state_mut(state)?.new_bag_items.clear();
    Ok(0)
}
