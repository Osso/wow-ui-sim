//! Native `table` extensions published by retail 12.1.5.
//!
//! `Blizzard_SharedXMLBase/TableUtil.lua` aliases this startup-critical subset
//! before other Blizzard modules can use it.

use super::stdlib_arguments::{optional_int32, table_argument};
use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::methods::create_table_with_capacity;
use crate::lua_bridge::stack_val;
#[cfg(modern_retail_api)]
use crate::lua_bridge::table_set_rust_fn_static;
use crate::lua_bridge::table_set_rust_fn_unpaired;
use rilua::LuaResult;
use rilua::Val;
use rilua::runtime_error;
use rilua::vm::gc::arena::GcRef;
use rilua::vm::state::LuaState;
use rilua::vm::table::Table;
pub(super) use sim_base::lua_api::globals::real::table_extensions::argument_table;

#[cfg(modern_retail_api)]
pub fn register_wipe(state: &mut LuaState) -> LuaResult<()> {
    let table = table_library(state)?;
    let wipe = crate::lua_api::globals::utility_system_spell::table_wipe;
    table_set_rust_fn_static(state, table, "wipe", wipe)
}

pub fn register_secure_count(state: &mut LuaState) -> LuaResult<()> {
    let secure_table = crate::c_api::ensure_secure_namespace(state, "table")?;
    // R88t verifies a distinct C function object for the secure table.count entry. Evidence: pr46-49-decomp-answers.md, sections R88t.
    table_set_rust_fn_unpaired(state, secure_table, "count", count)
}

pub fn table_library(state: &mut LuaState) -> LuaResult<GcRef<Table>> {
    let key = state.gc.intern_string_static(b"table");
    let Some(globals) = state.gc.tables.get(state.global) else {
        return Err(runtime_error("global table has been collected"));
    };
    let Val::Table(table) = globals.get_str(key, &state.gc.string_arena) else {
        return Err(runtime_error("table library is unavailable"));
    };
    Ok(table)
}

// Wowless wowf/apis.yaml has no usage rule for contains, removevalue, or keys.
fn table_argument_with_profile_usage(state: &LuaState, usage: &str) -> LuaResult<GcRef<Table>> {
    if ACTIVE == ClientProfile::WowForever {
        argument_table(state, 1)
    } else {
        table_argument(state, usage)
    }
}

pub(super) fn table_len(state: &LuaState, table: GcRef<Table>) -> LuaResult<usize> {
    state
        .gc
        .tables
        .get(table)
        .map(|table| table.len(&state.gc.string_arena))
        .ok_or_else(|| runtime_error("table has been collected"))
}

pub(super) fn table_value(state: &LuaState, table: GcRef<Table>, index: usize) -> LuaResult<Val> {
    state
        .gc
        .tables
        .get(table)
        .map(|table| table.get_int(index as i64))
        .ok_or_else(|| runtime_error("table has been collected"))
}

pub(super) fn set_table_value(
    state: &mut LuaState,
    table: GcRef<Table>,
    key: Val,
    value: Val,
) -> LuaResult<()> {
    let table_ref = table;
    let Some(table) = state.gc.tables.get_mut(table_ref) else {
        return Err(runtime_error("table has been collected"));
    };
    table.raw_set(key, value, &state.gc.string_arena)?;
    state.gc.barrier_back(table_ref);
    Ok(())
}

pub fn index_of(state: &mut LuaState) -> LuaResult<u32> {
    const USAGE: &str = "Usage: local index = table.indexof(table [, value])";
    let table = table_argument(state, USAGE)?;
    let target = stack_val(state, 2);
    for index in 1.. {
        let value = table_value(state, table, index)?;
        if value.is_nil() {
            state.push(Val::Nil);
            return Ok(1);
        }
        if value == target {
            state.push(Val::Num(index as f64));
            return Ok(1);
        }
    }
    unreachable!("unbounded loop returns at first nil")
}

pub fn contains(state: &mut LuaState) -> LuaResult<u32> {
    const USAGE: &str = "Usage: local containsValue = table.contains(table [, value])";
    let table = table_argument_with_profile_usage(state, USAGE)?;
    let target = stack_val(state, 2);
    let mut key = Val::Nil;
    loop {
        let next = state
            .gc
            .tables
            .get(table)
            .ok_or_else(|| runtime_error("table has been collected"))?
            .next(key, &state.gc.string_arena)?;
        let Some((next_key, value)) = next else {
            state.push(Val::Bool(false));
            return Ok(1);
        };
        if value == target {
            state.push(Val::Bool(true));
            return Ok(1);
        }
        key = next_key;
    }
}

fn count_entries(state: &LuaState, table: GcRef<Table>) -> LuaResult<usize> {
    let mut count = 0;
    let mut key = Val::Nil;
    loop {
        let next = state
            .gc
            .tables
            .get(table)
            .ok_or_else(|| runtime_error("table has been collected"))?
            .next(key, &state.gc.string_arena)?;
        let Some((next_key, _)) = next else {
            return Ok(count);
        };
        count += 1;
        key = next_key;
    }
}

pub fn count(state: &mut LuaState) -> LuaResult<u32> {
    let table = table_argument(state, "Usage: local count = table.count(table)")?;
    state.push(Val::Num(count_entries(state, table)? as f64));
    Ok(1)
}

pub fn is_empty(state: &mut LuaState) -> LuaResult<u32> {
    let table = table_argument(state, "Usage: local empty = table.isempty(table)")?;
    let empty = state
        .gc
        .tables
        .get(table)
        .ok_or_else(|| runtime_error("table has been collected"))?
        .next(Val::Nil, &state.gc.string_arena)?
        .is_none();
    state.push(Val::Bool(empty));
    Ok(1)
}

pub fn remove_unordered(state: &mut LuaState) -> LuaResult<u32> {
    const USAGE: &str = "Usage: local value = table.removeunordered(table [, index])";
    let table = table_argument(state, USAGE)?;
    let length = table_len(state, table)?;
    let index = optional_int32(state, 2, length as f64, USAGE)? as usize;
    super::table_freeze::ensure_mutable(state, table)?;
    if index == 0 || index > length {
        state.push(Val::Nil);
        return Ok(1);
    }
    let removed = table_value(state, table, index)?;
    let last = table_value(state, table, length)?;
    if index != length {
        set_table_value(state, table, Val::Num(index as f64), last)?;
    }
    set_table_value(state, table, Val::Num(length as f64), Val::Nil)?;
    state.push(removed);
    Ok(1)
}

pub fn remove_value(state: &mut LuaState) -> LuaResult<u32> {
    const USAGE: &str = "Usage: local removedCount = table.removevalue(table [, value])";
    let table = table_argument_with_profile_usage(state, USAGE)?;
    super::table_freeze::ensure_mutable(state, table)?;
    let target = stack_val(state, 2);
    let length = table_len(state, table)?;
    let values = (1..=length)
        .map(|index| table_value(state, table, index))
        .collect::<LuaResult<Vec<_>>>()?;
    let retained: Vec<_> = values
        .into_iter()
        .filter(|value| *value != target)
        .collect();
    for (index, value) in retained.iter().copied().enumerate() {
        set_table_value(state, table, Val::Num((index + 1) as f64), value)?;
    }
    for index in retained.len() + 1..=length {
        set_table_value(state, table, Val::Num(index as f64), Val::Nil)?;
    }
    state.push(Val::Num((length - retained.len()) as f64));
    Ok(1)
}

fn keys_or_values(state: &mut LuaState, source: GcRef<Table>, use_keys: bool) -> LuaResult<u32> {
    let destination = match create_table_with_capacity(state, count_entries(state, source)?) {
        Val::Table(table) => table,
        _ => unreachable!("table factory returns a table"),
    };
    let mut source_key = Val::Nil;
    let mut destination_index = 1;
    loop {
        let next = state
            .gc
            .tables
            .get(source)
            .ok_or_else(|| runtime_error("table has been collected"))?
            .next(source_key, &state.gc.string_arena)?;
        let Some((next_key, value)) = next else {
            state.push(Val::Table(destination));
            return Ok(1);
        };
        let output = if use_keys { next_key } else { value };
        set_table_value(
            state,
            destination,
            Val::Num(destination_index as f64),
            output,
        )?;
        destination_index += 1;
        source_key = next_key;
    }
}

pub fn keys(state: &mut LuaState) -> LuaResult<u32> {
    let source = table_argument_with_profile_usage(state, "Usage: local keys = table.keys(table)")?;
    keys_or_values(state, source, true)
}

pub fn values(state: &mut LuaState) -> LuaResult<u32> {
    let source = table_argument(state, "Usage: local values = table.values(table)")?;
    keys_or_values(state, source, false)
}
