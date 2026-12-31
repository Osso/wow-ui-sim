//! The battlemaster window of Classic and Wrath: offered instances and the selected line.
//! INFERRED from `BattlefieldFrame.lua` of both (docs/specs/classic-battleground-queue.md).

use crate::lua_api::methods::{borrow_state, borrow_state_mut};
use crate::lua_bridge::{FromStack, table_set_rust_fn_static};
use rilua::{LuaResult, Val, vm::gc::arena::GcRef, vm::state::LuaState, vm::table::Table};

/// The number that Lua uses for "First Available": Wrath counts the lines from zero.
const FIRST_LINE: i32 = if cfg!(feature = "client-wrath") { 0 } else { 1 };

pub(super) fn register(state: &mut LuaState, ns: GcRef<Table>) -> LuaResult<()> {
    let globals = state.global;
    table_set_rust_fn_static(
        state,
        globals,
        "CanJoinBattlefieldAsGroup",
        can_join_as_group,
    )?;
    // Retail, PTR and Forever have no other function of this window and no battlemaster.
    if cfg!(modern_retail_api) {
        return Ok(());
    }
    let (selection_table, get_name, set_name) = if cfg!(feature = "client-wrath") {
        (globals, "GetSelectedBattlefield", "SetSelectedBattlefield")
    } else {
        (
            ns,
            "GetSelectedBattlefieldIndex",
            "SetSelectedBattlefieldByIndex",
        )
    };
    table_set_rust_fn_static(state, selection_table, get_name, selected_index)?;
    table_set_rust_fn_static(state, selection_table, set_name, select_index)?;
    for (name, func) in [
        ("GetNumBattlefields", instance_count as rilua::RustFn),
        ("GetBattlefieldInstanceInfo", instance_info),
    ] {
        table_set_rust_fn_static(state, globals, name, func)?;
    }
    Ok(())
}

fn selected_index(state: &mut LuaState) -> LuaResult<u32> {
    let line = borrow_state(state)?.battlemaster_offer.selected_line;
    state.push(Val::Num(line as f64 + f64::from(FIRST_LINE)));
    Ok(1)
}

fn select_index(state: &mut LuaState) -> LuaResult<u32> {
    let index = i32::from_stack(state, 1)?;
    let line = usize::try_from(index.saturating_sub(FIRST_LINE)).unwrap_or(0);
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
