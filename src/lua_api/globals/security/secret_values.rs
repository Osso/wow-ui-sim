//! Secret-value predicates and scrub helpers.
//!
//! Only authentic VM secret wrappers are secret (VERIFIED for Retail
//! 12.1.5.70688 by R88ae.4: `issecretvalue` reads the value-slot marker; the
//! wrapper mapping is INFERRED simulator mapping).

use rilua::LuaApiMut;
use rilua::table_security::is_secret_value;
use rilua::vm::state::LuaState;
use rilua::vm::table::Table;
use rilua::{LuaResult, Val};
use std::collections::HashSet;

use super::register_if_missing;

pub(super) fn register_scrub_fallbacks(lua: &mut rilua::Lua) -> LuaResult<()> {
    register_if_missing(lua, "scrub", scrub)?;
    register_if_missing(lua, "scrubsecretvalues", scrub_secret_values)?;
    register_if_missing(lua, "secretwrap", pass_through)?;
    register_if_missing(lua, "secretunwrap", pass_through)?;
    Ok(())
}

/// `scrub(...)` — replace secret values and anything that is not a
/// boolean, number or string with nil.
fn scrub(state: &mut LuaState) -> LuaResult<u32> {
    scrub_arguments(state, |state, value| {
        matches!(value, Val::Bool(_) | Val::Num(_) | Val::Str(_)) && !is_secret_value(state, value)
    })
}

/// `scrubsecretvalues(...)` — replace only secret values with nil.
fn scrub_secret_values(state: &mut LuaState) -> LuaResult<u32> {
    scrub_arguments(state, |state, value| !is_secret_value(state, value))
}

fn scrub_arguments(
    state: &mut LuaState,
    keep: impl Fn(&mut LuaState, Val) -> bool,
) -> LuaResult<u32> {
    let nargs = state.top.saturating_sub(state.base);
    for index in state.base..state.base + nargs {
        let value = state.stack_get(index);
        if !keep(state, value) {
            state.stack_set(index, Val::Nil);
        }
    }
    Ok(nargs as u32)
}

/// `secretwrap` and `secretunwrap` of a client without secret values: the same value.
fn pass_through(state: &mut LuaState) -> LuaResult<u32> {
    if state.top <= state.base {
        state.push(Val::Nil);
    }
    Ok(1)
}

/// Recursive deep secret check: walks nested tables looking for any
/// secret value. Used by `canaccesstable` (the deep
/// accessibility check) and internally by `table_is_secret`. The other
/// checks inspect only the value itself: this walk traverses an entire
/// frame's table tree, which is prohibitively expensive in pool Release hot
/// paths (`SecureObjectPoolMixin:CheckAllowReleaseObject` calls
/// `issecretvalue` on every released frame, plus SecureMap/SecureStack
/// assertions on every reclaim).
pub(super) fn value_is_secret(
    state: &mut LuaState,
    value: Val,
    visited: &mut HashSet<rilua::vm::gc::arena::GcRef<Table>>,
) -> bool {
    if is_secret_value(state, value) {
        return true;
    }

    match value {
        Val::Table(table_ref) => table_is_secret(state, table_ref, visited),
        _ => false,
    }
}

pub(super) fn table_is_secret(
    state: &mut LuaState,
    table_ref: rilua::vm::gc::arena::GcRef<Table>,
    visited: &mut HashSet<rilua::vm::gc::arena::GcRef<Table>>,
) -> bool {
    if !visited.insert(table_ref) {
        return false;
    }

    let Some(table) = state.gc.tables.get(table_ref) else {
        return false;
    };

    let mut entries = Vec::new();
    for (index, value) in table.array_slice().iter().copied().enumerate() {
        if !value.is_nil() {
            entries.push((Val::Num((index + 1) as f64), value));
        }
    }
    entries.extend(table.hash_entries());
    entries.into_iter().any(|(key, value)| {
        value_is_secret(state, key, visited) || value_is_secret(state, value, visited)
    })
}
