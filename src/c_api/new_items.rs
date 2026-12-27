//! R88h19: INFERRED newness on bag arrival; native timing is unknown.
//! Existing inventory at startup is not new. Newness belongs to a bag slot
//! until the item is removed or the player acknowledges it.

use crate::c_api::owned_stock::{
    publish_bag_update_delayed, publish_owned_counts, refresh_changed_slots,
};
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::{borrow_state, borrow_state_mut};
use crate::lua_bridge::{FromStack, table_set_rust_fn_static};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

pub(crate) fn publish_bag_receipt(state: &mut LuaState, bag: i32) -> LuaResult<()> {
    publish_bag_receipts(state, [bag])
}

/// The events of a complete change of `bags`. A change without a bag sends only those of the counts.
pub(crate) fn publish_bag_receipts(
    state: &mut LuaState,
    bags: impl IntoIterator<Item = i32>,
) -> LuaResult<()> {
    let mut bags = bags.into_iter().peekable();
    if bags.peek().is_none() {
        return publish_owned_counts(state);
    }
    publish_bag_updates(state, bags)?;
    publish_bag_update_delayed(state)
}

/// The one sender of BAG_UPDATE, after the action slots of the changed items. The caller already
/// changed the bags, and ends the change with `publish_bag_update_delayed`.
pub(crate) fn publish_bag_updates(
    state: &mut LuaState,
    bags: impl IntoIterator<Item = i32>,
) -> LuaResult<()> {
    // A reagent of a spell can be in the bags.
    borrow_state_mut(state)?.usability_watch.mark_dirty();
    super::item_spell::item_equip::release_changed_left_over_locks(state)?;
    refresh_changed_slots(state)?;
    for bag in bags {
        dispatch_event_now(state, "BAG_UPDATE", &[Val::Num(f64::from(bag))])?;
    }
    Ok(())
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
