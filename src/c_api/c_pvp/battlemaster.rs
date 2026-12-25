//! The battlemaster window of Classic: offered instances and the selected line.
//! INFERRED from `Classic/BattlefieldFrame.lua` (docs/specs/classic-battleground-queue.md).

use crate::lua_api::methods::{borrow_state, borrow_state_mut};
use crate::lua_bridge::{FromStack, table_set_rust_fn_static};
use rilua::{LuaResult, Val, vm::gc::arena::GcRef, vm::state::LuaState, vm::table::Table};

pub(super) fn register(state: &mut LuaState, ns: GcRef<Table>) -> LuaResult<()> {
    for (name, func) in [
        (
            "GetSelectedBattlefieldIndex",
            selected_index as rilua::RustFn,
        ),
        ("SetSelectedBattlefieldByIndex", select_index),
    ] {
        table_set_rust_fn_static(state, ns, name, func)?;
    }
    let globals = state.global;
    for (name, func) in [
        ("GetNumBattlefields", instance_count as rilua::RustFn),
        ("GetBattlefieldInstanceInfo", instance_info),
        ("CanJoinBattlefieldAsGroup", can_join_as_group),
    ] {
        table_set_rust_fn_static(state, globals, name, func)?;
    }
    Ok(())
}

fn selected_index(state: &mut LuaState) -> LuaResult<u32> {
    let line = borrow_state(state)?.battlemaster_offer.selected_line;
    state.push(Val::Num((line + 1) as f64));
    Ok(1)
}

fn select_index(state: &mut LuaState) -> LuaResult<u32> {
    let index = i32::from_stack(state, 1)?;
    let line = usize::try_from(index).unwrap_or(0).saturating_sub(1);
    borrow_state_mut(state)?.battlemaster_offer.selected_line = line;
    Ok(0)
}

fn instance_count(state: &mut LuaState) -> LuaResult<u32> {
    let count = borrow_state(state)?.battlemaster_offer.instance_ids.len();
    state.push(Val::Num(count as f64));
    Ok(1)
}

/// The list row counts from one and does not include the "First Available" line.
fn instance_info(state: &mut LuaState) -> LuaResult<u32> {
    let row = usize::try_from(i32::from_stack(state, 1)?).unwrap_or(0);
    let instance_id = borrow_state(state)?
        .battlemaster_offer
        .instance_on_line(row);
    state.push(Val::Num(f64::from(instance_id)));
    Ok(1)
}

fn can_join_as_group(state: &mut LuaState) -> LuaResult<u32> {
    let can_join = borrow_state(state)?.battlemaster_offer.can_join_as_group;
    state.push(Val::Bool(can_join));
    Ok(1)
}
