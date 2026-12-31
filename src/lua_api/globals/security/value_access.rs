//! Value-access fallbacks: `issecurevariable`, `issecretvalue`,
//! `canaccessvalue`, `canaccessallvalues`, `canaccesstable`, plus the
//! per-slot taint-marking helpers.

use rilua::vm::callinfo::TaintName;
use rilua::vm::state::LuaState;
use rilua::vm::table::Table;
use rilua::{LuaResult, Val};
use std::collections::HashSet;

use crate::lua_api::methods::{registry_get, val_to_string};
use crate::lua_bridge::stack_val;

use super::register_if_missing;
use super::secret_values::{mark_secret_value, table_is_secret, value_is_secret_shallow};

pub(super) fn register_value_access_fallbacks(lua: &mut rilua::Lua) -> LuaResult<()> {
    register_if_missing(lua, "issecretvalue", issecretvalue_fallback)?;
    register_if_missing(lua, "canaccessvalue", canaccessvalue_fallback)?;
    register_if_missing(lua, "canaccessallvalues", canaccessallvalues_fallback)?;
    register_if_missing(lua, "canaccesstable", canaccesstable_fallback)?;
    Ok(())
}

pub(super) fn mark_secret_values(state: &mut LuaState) -> LuaResult<u32> {
    let nargs = state.top.saturating_sub(state.base);
    for index in 0..nargs {
        mark_secret_value(state, state.stack_get(state.base + index));
    }
    Ok(0)
}

pub(super) fn mark_slot_taint(state: &mut LuaState) -> LuaResult<u32> {
    let table_val = state.stack_get(state.base);
    let key_val = state.stack_get(state.base + 1);
    let taint_val = state.stack_get(state.base + 2);
    let Some(taint) = val_to_string(state, taint_val) else {
        return Ok(0);
    };
    let Val::Table(table_ref) = table_val else {
        return Ok(0);
    };
    set_slot_taint(state, table_ref, key_val, &taint);
    Ok(0)
}

// Clean-room 2026-12-20 item 12, Retail and Forever usage and result shape.
const VERIFIED_VARIABLE_SECURITY_CONTRACT: bool = cfg!(any(
    feature = "retail-12-1-5",
    feature = "client-wowforever"
));

/// Elune `issecurevalue`: secure flag, then the taint source or nil. rilua has
/// no per-value taint, so only the caller's taint counts (INFERRED). VERIFIED (answer 425 B1a):
/// nil and no argument are secure.
pub(super) fn issecurevalue(state: &mut LuaState) -> LuaResult<u32> {
    let taint = match stack_val(state, 1) {
        Val::Nil => None,
        _ => crate::lua_api::taint::current_stack_taint(state),
    };
    let secure = Val::Bool(taint.is_none());
    let source = taint.map_or(Val::Nil, |name| {
        Val::Str(state.gc.intern_string(name.as_bytes()))
    });
    state.push(secure);
    state.push(source);
    Ok(2)
}

pub(super) fn issecurevariable_override(state: &mut LuaState) -> LuaResult<u32> {
    let nargs = state.top.saturating_sub(state.base);
    let first = state.stack_get(state.base);
    let second = state.stack_get(state.base + 1);
    let (table_ref, key_val) = match first {
        Val::Table(table_ref)
            if !matches!(second, Val::Nil)
                && (!VERIFIED_VARIABLE_SECURITY_CONTRACT || nargs >= 2) =>
        {
            (table_ref, second)
        }
        Val::Str(_) | Val::Num(_) if !VERIFIED_VARIABLE_SECURITY_CONTRACT || nargs == 1 => {
            (state.global, first)
        }
        _ if VERIFIED_VARIABLE_SECURITY_CONTRACT => {
            return Err(rilua::runtime_error(
                r#"Usage: issecurevariable([table,] "variable")"#,
            ));
        }
        _ => return Ok(push_variable_security(state, None)),
    };

    let taint = slot_taint_for_key(state, table_ref, key_val)
        .or_else(|| named_view_slot_taint_for_key(state, table_ref, key_val))
        .or_else(|| global_shadow_slot_taint_for_key(state, table_ref, key_val));
    Ok(push_variable_security(state, taint))
}

fn push_variable_security(state: &mut LuaState, taint: Option<TaintName>) -> u32 {
    match taint {
        Some(taint) => {
            let source = Val::Str(state.gc.intern_string(taint.as_bytes()));
            state.push(Val::Bool(false));
            state.push(source);
            2
        }
        None => {
            state.push(Val::Bool(true));
            if VERIFIED_VARIABLE_SECURITY_CONTRACT {
                state.push(Val::Nil);
                2
            } else {
                1
            }
        }
    }
}

fn slot_taint_for_key(
    state: &LuaState,
    table_ref: rilua::vm::gc::arena::GcRef<Table>,
    key_val: Val,
) -> Option<TaintName> {
    let table = state.gc.tables.get(table_ref)?;
    match key_val {
        Val::Str(s) => {
            let bytes = state.gc.string_arena.get(s)?.data();
            table.get_slot_taint_str(bytes).cloned()
        }
        Val::Num(n) if n.is_finite() && (n as i64) as f64 == n => {
            table.get_slot_taint_int(n as i64).cloned()
        }
        _ => None,
    }
}

/// The frame behind a named forbidden view. The view stores into the frame, so
/// the frame's table holds the field tags.
pub(crate) fn named_view_target(
    state: &mut LuaState,
    table_ref: rilua::vm::gc::arena::GcRef<Table>,
) -> Option<rilua::vm::gc::arena::GcRef<Table>> {
    let Val::Table(views_ref) = registry_get(state, "__wow_named_forbidden_views") else {
        return None;
    };
    let views = state.gc.tables.get(views_ref)?;
    match views.get(Val::Table(table_ref), &state.gc.string_arena) {
        Val::Table(target) => Some(target),
        _ => None,
    }
}

fn named_view_slot_taint_for_key(
    state: &mut LuaState,
    table_ref: rilua::vm::gc::arena::GcRef<Table>,
    key_val: Val,
) -> Option<TaintName> {
    let target = named_view_target(state, table_ref)?;
    slot_taint_for_key(state, target, key_val)
}

fn global_shadow_slot_taint_for_key(
    state: &LuaState,
    table_ref: rilua::vm::gc::arena::GcRef<Table>,
    key_val: Val,
) -> Option<TaintName> {
    if table_ref != state.global {
        return None;
    }
    let runtime = state.global_slots.as_ref()?;
    let shadow_key = runtime.shadow_registry_key?;
    let registry = state.gc.tables.get(state.registry)?;
    let Val::Table(shadow_ref) = registry.get_str(shadow_key, &state.gc.string_arena) else {
        return None;
    };
    slot_taint_for_key(state, shadow_ref, key_val)
}

fn set_slot_taint(
    state: &mut LuaState,
    table_ref: rilua::vm::gc::arena::GcRef<Table>,
    key_val: Val,
    taint: &str,
) {
    let Some(table) = state.gc.tables.get_mut(table_ref) else {
        return;
    };
    match key_val {
        Val::Str(s) => {
            let Some(bytes) = state.gc.string_arena.get(s).map(|ls| ls.data().to_vec()) else {
                return;
            };
            table.set_slot_taint_str(&bytes, taint);
        }
        Val::Num(n) if n.is_finite() && (n as i64) as f64 == n => {
            table.set_slot_taint_int(n as i64, taint);
        }
        _ => {}
    }
}

/// `issecretvalue(v)` checks the value's secret marker. On Retail, a
/// `loadstring` function's closure-source taint alone is not secret.
/// Historical Retail without `retail-12-0-5` still writes identity markers to
/// the legacy registry, but this lookup does not read them. That behavior is UNKNOWN.
fn issecretvalue_fallback(state: &mut LuaState) -> LuaResult<u32> {
    let value = first_argument(state);
    let secret = value_is_secret_shallow(state, value);
    state.push(Val::Bool(secret));
    Ok(1)
}

/// The first argument, or nil when the call has none. Slots at or above
/// `top` may hold stale values from earlier calls.
fn first_argument(state: &LuaState) -> Val {
    if state.top > state.base {
        state.stack_get(state.base)
    } else {
        Val::Nil
    }
}

/// `canaccessvalue(v)` — returns true for non-secret values.
fn canaccessvalue_fallback(state: &mut LuaState) -> LuaResult<u32> {
    let value = first_argument(state);
    let secret = value_is_secret_shallow(state, value);
    state.push(Val::Bool(!secret));
    Ok(1)
}

/// `canaccessallvalues(...)` — returns true only if every argument is
/// non-secret.
fn canaccessallvalues_fallback(state: &mut LuaState) -> LuaResult<u32> {
    let nargs = state.top.saturating_sub(state.base);
    let mut accessible = true;
    for index in 0..nargs {
        if value_is_secret_shallow(state, state.stack_get(state.base + index)) {
            accessible = false;
            break;
        }
    }
    state.push(Val::Bool(accessible));
    Ok(1)
}

/// `canaccesstable(t)` returns true only for non-secret tables. On Retail,
/// closure-source taint alone does not make a function secret.
fn canaccesstable_fallback(state: &mut LuaState) -> LuaResult<u32> {
    let value = state.stack_get(state.base);
    let accessible = match value {
        Val::Table(table_ref) => !table_is_secret(state, table_ref, &mut HashSet::new()),
        _ => !value_is_secret_shallow(state, value),
    };
    state.push(Val::Bool(accessible));
    Ok(1)
}
