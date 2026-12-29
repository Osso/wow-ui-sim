//! `table.create` and the three table counts. Wrath 3.3.5a has none of these names, so it does not
//! compile this file. `real::table_extensions` has the one-value `table.count` of the other clients.

use crate::c_api::read_untainted_signed32;
use crate::lua_api::methods::table_get_static;
use crate::lua_bridge::{stack_val, table_set_rust_fn_static};
use rilua::vm::gc::arena::GcRef;
use rilua::vm::state::LuaState;
use rilua::vm::table::Table;
use rilua::{LuaError, LuaResult, Val};

pub(super) fn register(state: &mut LuaState) -> LuaResult<()> {
    let Val::Table(table_ref) = table_get_static(state, Val::Table(state.global), "table") else {
        return Ok(());
    };
    #[cfg(classic_client_api)]
    table_set_rust_fn_static(state, table_ref, "count", table_count)?;
    #[cfg(feature = "table-count-info")]
    table_set_rust_fn_static(state, table_ref, "getcountinfo", table_getcountinfo)?;
    table_set_rust_fn_static(state, table_ref, "create", table_create)
}

/// table.create(arraySizeHint [, nodeSizeHint]) — return an empty preallocated table.
fn table_create(state: &mut LuaState) -> LuaResult<u32> {
    let array_capacity = read_table_capacity(state, 1)?;
    let hash_capacity = read_table_capacity(state, 2)?;
    let table_ref = state
        .gc
        .alloc_table(Table::with_sizes(array_capacity, hash_capacity));
    state.push(Val::Table(table_ref));
    Ok(1)
}

fn read_table_capacity(state: &LuaState, index: i32) -> LuaResult<usize> {
    const USAGE: &str = "Usage: local table = table.create(arraySizeHint [, nodeSizeHint])";
    const MAX_HINT: i32 = 1_048_576;

    if index == 2 && stack_val(state, index).is_nil() {
        return Ok(0);
    }
    let hint = read_untainted_signed32(state, index, USAGE)
        .map_err(|reason| table_create_error(state, index as usize, &reason))?;
    Ok(hint.clamp(0, MAX_HINT) as usize)
}

fn table_create_error(state: &LuaState, index: usize, reason: &str) -> LuaError {
    let error = rilua::stdlib::arg_error(state, index, reason);
    // arg_error resolves the name but does not add the direct Lua caller's location.
    let Some(caller) = state.call_stack[..state.ci].last() else {
        return error;
    };
    let Val::Function(function) = state.stack_get(caller.func) else {
        return error;
    };
    let Some(rilua::vm::closure::Closure::Lua(closure)) = state.gc.closures.get(function) else {
        return error;
    };
    let proto = &closure.proto;
    let Some(line) = proto.line_info.get(caller.saved_pc.saturating_sub(1)) else {
        return error;
    };
    rilua::runtime_error(format!("{}:{line}: {error}", proto.short_source))
}

/// `table.count(tbl)` of Mists, Era and Anniversary. VERIFIED for Mists, INFERRED for the other two
/// (clean room 358): nil is an error without a location, any other value gives no result, and a key
/// above the signed 32-bit range is no array key.
#[cfg(classic_client_api)]
fn table_count(state: &mut LuaState) -> LuaResult<u32> {
    const NIL_ERROR: &str = "bad argument #1 to '?' (Usage: local numTableNodes, numArrayNodes, maxArrayIndex = table.count(table))";
    match stack_val(state, 1) {
        Val::Nil => Err(LuaError::Runtime(rilua::RuntimeError {
            message: NIL_ERROR.into(),
            level: 0,
            traceback: vec![],
        })),
        Val::Table(table_ref) => push_counts(state, table_ref, i32::MAX as usize),
        _ => Ok(0),
    }
}

#[cfg(feature = "table-count-info")]
fn table_getcountinfo(state: &mut LuaState) -> LuaResult<u32> {
    const USAGE: &str = "Usage: local numEntries, numPositiveIntegerKeys, maxPositiveIntegerKey = table.getcountinfo(table)";
    let table_ref = crate::lua_api::globals::real::stdlib_arguments::table_argument(state, USAGE)?;
    push_counts(state, table_ref, usize::MAX)
}

fn push_counts(
    state: &mut LuaState,
    table_ref: GcRef<Table>,
    last_array_key: usize,
) -> LuaResult<u32> {
    let counts = count_table_entries(state, table_ref, last_array_key)?;
    state.push(Val::Num(counts.total_nodes as f64));
    state.push(Val::Num(counts.array_nodes as f64));
    state.push(Val::Num(counts.max_array_index as f64));
    Ok(3)
}

#[derive(Default)]
struct TableCounts {
    total_nodes: usize,
    array_nodes: usize,
    max_array_index: usize,
}

fn count_table_entries(
    state: &LuaState,
    table_ref: GcRef<Table>,
    last_array_key: usize,
) -> LuaResult<TableCounts> {
    let Some(table) = state.gc.tables.get(table_ref) else {
        return Ok(TableCounts::default());
    };

    let mut counts = TableCounts::default();
    let mut key = Val::Nil;
    while let Some((next_key, _)) = table.next(key, &state.gc.string_arena)? {
        counts.total_nodes += 1;
        if let Some(index) = array_key(next_key).filter(|index| *index <= last_array_key) {
            counts.array_nodes += 1;
            counts.max_array_index = counts.max_array_index.max(index);
        }
        key = next_key;
    }
    Ok(counts)
}

/// The whole number from 1 that `key` holds.
fn array_key(key: Val) -> Option<usize> {
    let Val::Num(number) = key else {
        return None;
    };
    let index = number as usize;
    (index > 0 && index as f64 == number).then_some(index)
}
