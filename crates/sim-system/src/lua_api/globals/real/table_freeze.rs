//! Shallow table immutability, independent of rilua's recursive GC freezing.
use rilua::vm::gc::arena::GcRef;
use rilua::vm::state::LuaState;
use rilua::vm::table::Table;
use rilua::{LuaApiMut, LuaResult, Val, runtime_error};
pub(crate) use sim_base::lua_api::globals::real::table_freeze::ensure_mutable;
pub(crate) use sim_base::lua_api::globals::real::table_freeze::insert;
pub(super) use sim_base::lua_api::globals::real::table_freeze::is_table_frozen;
pub(crate) use sim_base::lua_api::globals::real::table_freeze::remove;

use super::stdlib_arguments::table_argument;
use super::table_extensions::{argument_table, table_library};
use crate::client_profile::ACTIVE;
use crate::lua_bridge::table_set_rust_fn_static;

pub fn register_all(lua: &mut rilua::Lua) -> LuaResult<()> {
    let state = lua.state_mut();
    let table = table_library(state)?;
    table_set_rust_fn_static(state, table, "freeze", freeze)?;
    table_set_rust_fn_static(state, table, "isfrozen", is_frozen)?;
    table_set_rust_fn_static(state, table, "insert", insert)?;
    table_set_rust_fn_static(state, table, "remove", remove)?;
    table_set_rust_fn_static(state, table, "sort", sort)?;
    Ok(())
}

/// The Classic clients have the plain Lua text in place of the usage (answer 347 part 2b).
fn checked_table(state: &LuaState, usage: &str) -> LuaResult<GcRef<Table>> {
    if ACTIVE.is_classic() {
        argument_table(state, 1)
    } else {
        table_argument(state, usage)
    }
}

fn freeze(state: &mut LuaState) -> LuaResult<u32> {
    let table = checked_table(state, "Usage: local frozen = table.freeze(table)")?;
    state
        .gc
        .tables
        .get_mut(table)
        .ok_or_else(|| runtime_error("table has been collected"))?
        .make_read_only();
    if cfg!(any(
        feature = "retail-12-1-5",
        feature = "client-wowforever",
        classic_client_api
    )) {
        state.push(Val::Table(table));
        Ok(1)
    } else {
        Ok(0)
    }
}

fn is_frozen(state: &mut LuaState) -> LuaResult<u32> {
    let table = checked_table(state, "Usage: local frozen = table.isfrozen(table)")?;
    state.push(Val::Bool(is_table_frozen(state, table)));
    Ok(1)
}

fn sort(state: &mut LuaState) -> LuaResult<u32> {
    ensure_mutable(state, argument_table(state, 1)?)?;
    rilua::stdlib::table::tab_sort(state)
}
