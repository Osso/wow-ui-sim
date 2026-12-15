//! Environment-local ordinary global event callbacks.
//!
//! VERIFIED (cleanroom-answer-9, Retail 70688 / Forever 70707): the four
//! globals are native C functions (Register also as frame methods; the
//! `*Global` names are absent — do not add them). Unknown events raise
//! `RegisterEventCallback Attempt to register unknown event "%s"` (unit
//! variant likewise; `UnregisterEventCallback` keeps the "register" wording,
//! `UnregisterUnitEventCallback` says "unregister"). At most one boolean is
//! returned, true on success; error paths return 0 results. INFERRED:
//! duplicate registration returns false with 1 result. W26 eligibility:
//! plain form reuses the frame 11-event selector (`is_callback_event`,
//! membership INFERRED); restricted members return false (VERIFIED code 3);
//! unit form keeps registerable events plus INFERRED UNIT_HEALTH.

use crate::lua_api::methods::{
    create_table, registry_get, registry_table_or_create, table_get, table_set, val_to_string,
};
use crate::lua_api::script_helpers::protected_call_state;
use crate::lua_bridge::stack_val;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val, runtime_error};

const REGISTRY_KEY: &str = "__global_event_callbacks";
const UNIT_REGISTRY_KEY: &str = "__global_unit_event_callbacks";

pub(crate) fn container_invoker(state: &mut LuaState, callback: Val) -> Option<Val> {
    if !matches!(callback, Val::Userdata(_)) {
        return None;
    }
    let bridge = registry_get(state, "__wow_function_containers");
    let Val::Table(objects) = table_get(state, bridge, "objects") else {
        return None;
    };
    let backing = state
        .gc
        .tables
        .get(objects)?
        .get(callback, &state.gc.string_arena);
    if !matches!(backing, Val::Table(_)) {
        return None;
    }
    let invoke = table_get(state, bridge, "invoke");
    matches!(invoke, Val::Function(_)).then_some(invoke)
}

fn event_name(state: &mut LuaState) -> LuaResult<String> {
    // VERIFIED: arg1 must be a string or a number (Unregister); register
    // takes cstring. Numbers stringify via val_to_string as unknown events.
    match stack_val(state, 1) {
        Val::Str(_) | Val::Num(_) => {}
        _ => return Err(runtime_error("event name must be a string or number")),
    }
    Ok(val_to_string(state, stack_val(state, 1)).unwrap_or_default())
}

/// W26 eligibility, VERIFIED: one fixed 11-hash set gates the plain form
/// (same gate as the frame method form); per-event membership and the unit
/// form's extra single-hash gate are INFERRED/UNKNOWN. Plain non-members
/// (e.g. PLAYER_ENTERING_WORLD, UNIT_HEALTH) raise the unknown-event error;
/// restricted members (e.g. MINIMAP_PING) return false as one result.
/// INFERRED unit gate: known event or UNIT_HEALTH; other registerable unit
/// events keep prior behavior (unknown).
fn ensure_eligible(event: &str, message: &str, unit_form: bool) -> LuaResult<()> {
    let eligible = if unit_form {
        crate::event::is_valid_event(event) || event == "UNIT_HEALTH"
    } else {
        crate::event::is_callback_event(event)
    };
    if eligible {
        Ok(())
    } else {
        Err(runtime_error(format!("{message} \"{event}\"")))
    }
}

fn checked_callback(state: &mut LuaState) -> LuaResult<Val> {
    let callback = stack_val(state, 2);
    if !matches!(callback, Val::Function(_)) && container_invoker(state, callback).is_none() {
        return Err(runtime_error(
            "event callback must be a function or FunctionContainer",
        ));
    }
    Ok(callback)
}

fn arguments(state: &mut LuaState, message: &str, unit_form: bool) -> LuaResult<(String, Val)> {
    let event = event_name(state)?;
    ensure_eligible(&event, message, unit_form)?;
    Ok((event, checked_callback(state)?))
}

fn push_registration(state: &mut LuaState, existed: bool, event: &str) -> LuaResult<u32> {
    // VERIFIED code 3: restricted returns false. Registration is stored first
    // (frame-method precedent): restricted combat-log callbacks still deliver.
    if crate::event::is_restricted_event(event) {
        state.push(Val::Bool(false));
        return Ok(1);
    }
    push_register_result(state, existed)
}

fn callback_at(state: &LuaState, list: Val, index: usize) -> Val {
    let Val::Table(table) = list else {
        return Val::Nil;
    };
    state
        .gc
        .tables
        .get(table)
        .map_or(Val::Nil, |table| table.get_int(index as i64))
}

fn append(state: &mut LuaState, list: Val, index: usize, callback: Val) -> LuaResult<()> {
    let Val::Table(table) = list else {
        return Err(runtime_error("callback list is not a table"));
    };
    state
        .gc
        .tables
        .get_mut(table)
        .ok_or_else(|| runtime_error("callback list was collected"))?
        .raw_set(Val::Num(index as f64), callback, &state.gc.string_arena)?;
    state.gc.barrier_back(table);
    Ok(())
}

fn rebuild_callbacks(
    state: &mut LuaState,
    old: Val,
    replacement: Val,
    callback: Val,
    add: bool,
) -> LuaResult<bool> {
    let (mut destination, mut found, mut source) = (1usize, false, 1usize);
    loop {
        let existing = callback_at(state, old, source);
        if matches!(existing, Val::Nil) {
            break;
        }
        source += 1;
        let same = existing == callback;
        found |= same;
        if add || !same {
            append(state, replacement, destination, existing)?;
            destination += 1;
        }
    }
    // Simulator policy: duplicate registration is idempotent; insertion order wins.
    if add && !found {
        append(state, replacement, destination, callback)?;
    }
    Ok(found)
}

fn replace_callbacks(
    state: &mut LuaState,
    registry: Val,
    key: &str,
    callback: Val,
    add: bool,
) -> LuaResult<bool> {
    let old = table_get(state, registry, key);
    let replacement = create_table(state);
    let saved_top = state.top;
    state.push(replacement);
    let result = rebuild_callbacks(state, old, replacement, callback, add);
    state.top = saved_top;
    let found = result?;
    table_set(state, registry, key, replacement);
    Ok(found)
}

pub fn register_event_callback(state: &mut LuaState) -> LuaResult<u32> {
    let (event, callback) = arguments(
        state,
        "RegisterEventCallback Attempt to register unknown event",
    )?;
    let registry = registry_table_or_create(state, REGISTRY_KEY);
    let existed = replace_callbacks(state, registry, &event, callback, true)?;
    push_registration(state, existed, &event)
}

pub fn unregister_event_callback(state: &mut LuaState) -> LuaResult<u32> {
    let (event, callback) = arguments(
        state,
        "UnregisterEventCallback Attempt to register unknown event",
        false,
    )?;
    let registry = registry_table_or_create(state, REGISTRY_KEY);
    let existed = replace_callbacks(state, registry, &event, callback, false)?;
    push_unregister_result(state, existed)
}

fn push_unregister_result(state: &mut LuaState, existed: bool) -> LuaResult<u32> {
    // INFERRED (main W25 ruling): unregister returns one boolean — true when
    // a registration was removed, false when missing. Cleanroom UNKNOWN.
    state.push(Val::Bool(existed));
    Ok(1)
}

fn push_register_result(state: &mut LuaState, existed: bool) -> LuaResult<u32> {
    // VERIFIED: at most one boolean, true on success. INFERRED: duplicate → false.
    state.push(Val::Bool(!existed));
    Ok(1)
}

fn update_unit_callback(state: &mut LuaState, add: bool) -> LuaResult<u32> {
    let message = if add {
        "RegisterUnitEventCallback Attempt to register unknown event"
    } else {
        "UnregisterUnitEventCallback Attempt to unregister unknown event"
    };
    let (event, callback) = arguments(state, message, true)?;
    let unit = stack_val(state, 3);
    // Simulator policy: one nonempty unit token, without aliases or lists.
    if !matches!(unit, Val::Str(_)) {
        return Err(runtime_error("unit must be a nonempty string"));
    }
    let unit = val_to_string(state, unit).unwrap_or_default();
    if unit.is_empty() {
        return Err(runtime_error("unit must be a nonempty string"));
    }
    let registry = registry_table_or_create(state, UNIT_REGISTRY_KEY);
    let mut units = table_get(state, registry, &event);
    if !matches!(units, Val::Table(_)) {
        units = create_table(state);
        table_set(state, registry, &event, units);
    }
    let existed = replace_callbacks(state, units, &unit, callback, add)?;
    if add {
        push_registration(state, existed, &event)
    } else {
        push_unregister_result(state, existed)
    }
}

pub fn register_unit_event_callback(state: &mut LuaState) -> LuaResult<u32> {
    update_unit_callback(state, true)
}

pub fn unregister_unit_event_callback(state: &mut LuaState) -> LuaResult<u32> {
    update_unit_callback(state, false)
}

fn matching_unit_callbacks(state: &mut LuaState, event: &str, payload: &[Val]) -> Val {
    let Some(unit @ Val::Str(_)) = payload.first().copied() else {
        return Val::Nil;
    };
    let unit = val_to_string(state, unit).unwrap_or_default();
    let registry = registry_get(state, UNIT_REGISTRY_KEY);
    let units = table_get(state, registry, event);
    // Exact first-payload token matching is simulator policy.
    table_get(state, units, &unit)
}

/// Dispatch rooted immutable snapshots; mutations affect subsequent dispatches.
/// Protected-call errors are returned to the caller for normal error reporting.
pub fn dispatch_event_callbacks(
    state: &mut LuaState,
    event: &str,
    payload: &[Val],
) -> LuaResult<()> {
    let saved_top = state.top;
    // Root payload before any callbacks can allocate or trigger collection.
    for value in payload {
        state.push(*value);
    }
    let registry = registry_table_or_create(state, REGISTRY_KEY);
    let snapshot = table_get(state, registry, event);
    state.push(snapshot);
    let unit_snapshot = matching_unit_callbacks(state, event, payload);
    state.push(unit_snapshot);
    let mut args = Vec::with_capacity(payload.len() + 1);
    args.push(Val::Nil);
    args.extend_from_slice(payload);
    // Simulator policy: ordinary globals precede matching unit callbacks.
    let result = dispatch_snapshot(state, event, snapshot, &args)
        .and_then(|()| dispatch_snapshot(state, event, unit_snapshot, &args));
    state.top = saved_top;
    result
}

fn dispatch_snapshot(
    state: &mut LuaState,
    event: &str,
    snapshot: Val,
    args: &[Val],
) -> LuaResult<()> {
    let mut index = 1;
    loop {
        let callback = callback_at(state, snapshot, index);
        if matches!(callback, Val::Nil) {
            return Ok(());
        }
        let result = if let Some(invoke) = container_invoker(state, callback) {
            let mut container_args = Vec::with_capacity(args.len() + 1);
            container_args.push(callback);
            container_args.extend_from_slice(args);
            protected_call_state(state, invoke, &container_args)
        } else {
            protected_call_state(state, callback, args)
        };
        // Simulator policy: stop this dispatch at the first callback error.
        result.map_err(|error| {
            runtime_error(format!(
                "global callback for {event}: {}",
                val_to_string(state, error)
                    .unwrap_or_else(|| format!("{} error", error.type_name()))
            ))
        })?;
        index += 1;
    }
}
