//! Low-level helpers shared by the dropdown, template, and top-level modules.

use crate::lua_api::methods::create_string;
use crate::lua_api::methods::create_table;
use crate::lua_api::methods::extract_frame_id;
use crate::lua_api::methods::frame_ref;
use crate::lua_api::methods::get_or_create_frame_fields;
use crate::lua_api::methods::table_get;
use crate::lua_api::methods::table_set;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};
pub(crate) use sim_base::lua_api::globals::create_frame::helpers::apply_frame_mixin_with_partitions;
pub(crate) use sim_base::lua_api::globals::create_frame::helpers::apply_frame_mixins;
pub(crate) use sim_base::lua_api::globals::create_frame::helpers::resolve_xml_global;

// ---------------------------------------------------------------------------
// Global table helpers
// ---------------------------------------------------------------------------

/// Get a named global value from the Lua global table.
///
/// Content-hashes `name` on every call. When the caller holds a
/// pre-interned `GcRef<LuaString>` (e.g. via `HotLiteralHandles`),
/// prefer [`get_global_by_key`] to skip the hash.
pub fn get_global(state: &mut LuaState, name: &str) -> Val {
    let key = state.gc.intern_string(name.as_bytes());
    get_global_by_key(state, key)
}

/// Handle-aware variant of [`get_global`]: looks up `key` directly on
/// the global table without re-interning. Intended for callers that
/// cache the handle (e.g. consumers of the Track 1 hot-literal
/// registry).
pub(super) fn get_global_by_key(
    state: &LuaState,
    key: rilua::vm::gc::arena::GcRef<rilua::vm::string::LuaString>,
) -> Val {
    state
        .gc
        .tables
        .get(state.global)
        .map(|g| g.get_str(key, &state.gc.string_arena))
        .unwrap_or(Val::Nil)
}

/// Set a named global to a numeric value.
pub fn set_global_num(state: &mut LuaState, name: &str, value: f64) {
    set_global_raw(state, name, Val::Num(value));
}

/// Set a named global to any Val.
pub(super) fn set_global_raw(state: &mut LuaState, name: &str, value: Val) {
    let key = state.gc.intern_string(name.as_bytes());
    set_global_raw_by_key(state, key, value);
    crate::lua_api::global_slots::refresh_installed_slots_for_name(state, name);
}

/// Handle-aware variant of [`set_global_raw`]: writes `value` under
/// `key` on the global table without re-interning.
pub(super) fn set_global_raw_by_key(
    state: &mut LuaState,
    key: rilua::vm::gc::arena::GcRef<rilua::vm::string::LuaString>,
    value: Val,
) {
    let global = state.global;
    if let Some(g) = state.gc.tables.get_mut(global) {
        let _ = g.raw_set(Val::Str(key), value, &state.gc.string_arena);
    }
    state.gc.barrier_back(global);
}

// ---------------------------------------------------------------------------
// Frame field helpers
// ---------------------------------------------------------------------------

/// Set a named field (arg 2) on the frame (arg 1)'s fields table.
pub(super) fn set_frame_field(state: &mut LuaState, field_name: &str) -> LuaResult<u32> {
    let frame: Val = crate::lua_bridge::FromStack::from_stack(state, 1)?;
    let value: Val = crate::lua_bridge::FromStack::from_stack(state, 2)?;
    if let Some(id) = extract_frame_id(state, frame) {
        let fields = get_or_create_frame_fields(state, id);
        let key = create_string(state, field_name);
        if let Val::Table(fields_ref) = fields {
            if let Some(t) = state.gc.tables.get_mut(fields_ref) {
                let _ = t.raw_set(key, value, &state.gc.string_arena);
            }
            state.gc.barrier_back(fields_ref);
        }
        let frame_val = frame_ref(state, id)?;
        table_set(state, frame_val, field_name, value);
    }
    Ok(0)
}

/// Get a named field from the frame table in arg 1; push result, return 1.
pub(super) fn get_frame_field(state: &mut LuaState, field_name: &str) -> LuaResult<u32> {
    let frame: Val = crate::lua_bridge::FromStack::from_stack(state, 1)?;
    let value = table_get(state, frame, field_name);
    state.push(value);
    Ok(1)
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
// Frame strata parsing
// ---------------------------------------------------------------------------

pub(super) fn parse_frame_strata(strata: &str) -> Option<crate::widget::FrameStrata> {
    Some(
        if strata.eq_ignore_ascii_case("WORLD") || strata.eq_ignore_ascii_case("BACKGROUND") {
            crate::widget::FrameStrata::Background
        } else if strata.eq_ignore_ascii_case("LOW") {
            crate::widget::FrameStrata::Low
        } else if strata.eq_ignore_ascii_case("MEDIUM") {
            crate::widget::FrameStrata::Medium
        } else if strata.eq_ignore_ascii_case("HIGH") {
            crate::widget::FrameStrata::High
        } else if strata.eq_ignore_ascii_case("DIALOG") {
            crate::widget::FrameStrata::Dialog
        } else if strata.eq_ignore_ascii_case("FULLSCREEN") {
            crate::widget::FrameStrata::Fullscreen
        } else if strata.eq_ignore_ascii_case("FULLSCREEN_DIALOG") {
            crate::widget::FrameStrata::FullscreenDialog
        } else if strata.eq_ignore_ascii_case("TOOLTIP") {
            crate::widget::FrameStrata::Tooltip
        } else {
            return None;
        },
    )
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
