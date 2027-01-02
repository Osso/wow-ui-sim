//! Low-level helpers shared by the template and top-level modules.

use crate::lua_api::methods::create_table;
use crate::lua_api::methods::frame_ref;
use crate::lua_api::methods::table_get;
use crate::lua_api::methods::table_set;
use rilua::Val;
use rilua::vm::state::LuaState;
pub(crate) use sim_base::lua_api::globals::create_frame::helpers::apply_frame_mixin_with_partitions;
pub(crate) use sim_base::lua_api::globals::create_frame::helpers::apply_frame_mixins;
pub(crate) use sim_base::lua_api::globals::create_frame::helpers::resolve_xml_global;

// ---------------------------------------------------------------------------
// Global table helpers
// ---------------------------------------------------------------------------

/// Set a named global to any Val.
pub(super) fn set_global_raw(state: &mut LuaState, name: &str, value: Val) {
    let key = state.gc.intern_string(name.as_bytes());
    let global = state.global;
    if let Some(g) = state.gc.tables.get_mut(global) {
        let _ = g.raw_set(Val::Str(key), value, &state.gc.string_arena);
    }
    state.gc.barrier_back(global);
    crate::lua_api::global_slots::refresh_installed_slots_for_name(state, name);
}

/// Get a string-keyed value from a `Val::Table`.
pub(super) fn table_get_str(state: &mut LuaState, table: Val, key: &str) -> Val {
    let Val::Table(table_ref) = table else {
        return Val::Nil;
    };
    let key_ref = state.gc.intern_string(key.as_bytes());
    state
        .gc
        .tables
        .get(table_ref)
        .map(|t| t.get_str(key_ref, &state.gc.string_arena))
        .unwrap_or(Val::Nil)
}

// ---------------------------------------------------------------------------
// Parent array helpers
// ---------------------------------------------------------------------------

pub fn append_parent_array_entry(state: &mut LuaState, parent_id: u64, key: &str, child_id: u64) {
    let Ok(parent) = frame_ref(state, parent_id) else {
        return;
    };
    let Ok(child) = frame_ref(state, child_id) else {
        return;
    };
    let array = match table_get(state, parent, key) {
        Val::Table(existing) => Val::Table(existing),
        _ => {
            let created = create_table(state);
            table_set(state, parent, key, created);
            created
        }
    };
    let Val::Table(array_ref) = array else {
        return;
    };
    append_parent_array_value(state, array_ref, child);
}

fn append_parent_array_value(
    state: &mut LuaState,
    table_ref: rilua::vm::gc::arena::GcRef<rilua::vm::table::Table>,
    child: Val,
) {
    let next_index = next_table_array_index(state, table_ref);
    if let Some(table) = state.gc.tables.get_mut(table_ref) {
        let _ = table.raw_set(Val::Num(next_index as f64), child, &state.gc.string_arena);
    }
    state.gc.barrier_back(table_ref);
}

fn next_table_array_index(
    state: &LuaState,
    table_ref: rilua::vm::gc::arena::GcRef<rilua::vm::table::Table>,
) -> i64 {
    let mut index = 1_i64;
    while state
        .gc
        .tables
        .get(table_ref)
        .map(|table| !matches!(table.get_int(index), Val::Nil))
        .unwrap_or(false)
    {
        index += 1;
    }
    index
}
