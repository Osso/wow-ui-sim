//! Environment-local ordinary global event callbacks.
//!
//! W25–26: Retail, PTR and Forever share frame eligibility. Only MINIMAP_PING and
//! COMBAT_LOG_EVENT_UNFILTERED use the host restriction gate (cleanroom
//! answer 2026-12-16): a denied registration returns one false and stores
//! nothing, so it never delivers. Other restricted callback events refuse tainted
//! callers the same way; secure callers get true and receive them (item 59).
//! Duplicate adds return one false (INFERRED in answer-9); a missing removal
//! returns no value, because answer-9 leaves that outcome unknown and unknown
//! native behavior must stay failing rather than invent a false. PTR uses the
//! same model (INFERRED).

use crate::event::is_restricted_event;
use crate::event::valid_events::{STRICT_CALLBACKS, callback_eligible, callback_event_gated};
use crate::lua_api::methods::{
    borrow_state, create_table, registry_get, registry_table_or_create, table_get, table_set,
    val_to_string,
};
use crate::lua_api::script_balance::run_script;
use crate::lua_api::script_helpers::protected_call_state;
use crate::lua_api::taint::runtime_error_with_taint;
use crate::lua_api::timer_layout::function_container_data;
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

fn event_name(state: &LuaState, message: &str, unit: bool) -> LuaResult<String> {
    let value = stack_val(state, 1);
    if !STRICT_CALLBACKS {
        if !matches!(value, Val::Str(_)) {
            return Err(runtime_error("event name must be a string"));
        }
        let name = val_to_string(state, value).unwrap_or_default();
        if name.is_empty() {
            return Err(runtime_error("event name must not be empty"));
        }
        return Ok(name);
    }
    let original = match value {
        Val::Num(number) => number.to_string(),
        _ => val_to_string(state, value).unwrap_or_default(),
    };
    let key = original.to_ascii_uppercase();
    if !callback_eligible(&key, unit) {
        return Err(runtime_error_with_taint(
            state,
            &format!("{message} \"{original}\""),
        ));
    }
    Ok(key)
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
    Ok((
        event_name(state, message, unit_form)?,
        checked_callback(state)?,
    ))
}

pub(crate) fn callback_event_restricted(state: &LuaState, event: &str) -> LuaResult<bool> {
    if !callback_event_gated(event) {
        return Ok(false);
    }
    let sim = borrow_state(state)?;
    let restricted = match event {
        "MINIMAP_PING" => crate::c_api::restricted_actions::any_restriction_active(&sim),
        // INFERRED mapping: restriction type 0 is the host combat-restriction
        // state, including addonCombatRestrictionsForced; not player.in_combat.
        "COMBAT_LOG_EVENT_UNFILTERED" => {
            crate::c_api::restricted_actions::restriction_kind_active(&sim, 0)
        }
        _ => false,
    };
    Ok(restricted)
}

fn callback_denied_on_register(state: &LuaState, event: &str) -> LuaResult<bool> {
    if callback_event_gated(event) {
        return callback_event_restricted(state, event);
    }
    Ok(restricted_for_caller(state, event))
}

/// Restricted events are closed to addon code only (VERIFIED item 59, Retail 70688
/// and Forever 70707); secure `Blizzard_CombatLogProcessor.lua:21-23` registers them.
fn restricted_for_caller(state: &LuaState, event: &str) -> bool {
    is_restricted_event(event) && crate::lua_api::taint::is_active_stack_tainted(state)
}

fn callback_unit_denied(state: &LuaState, event: &str, add: bool) -> LuaResult<bool> {
    if callback_event_gated(event) {
        return callback_event_restricted(state, event);
    }
    Ok(add && restricted_for_caller(state, event))
}

fn push_denied(state: &mut LuaState) -> LuaResult<u32> {
    state.push(Val::Bool(false));
    Ok(1)
}

fn push_result(
    state: &mut LuaState,
    event: &str,
    changed: bool,
    legacy_register: bool,
) -> LuaResult<u32> {
    if !STRICT_CALLBACKS {
        if legacy_register {
            state.push(Val::Bool(true));
            return Ok(1);
        }
        return Ok(0);
    }
    if restricted_for_caller(state, event) && !callback_event_gated(event) {
        state.push(Val::Bool(false));
        return Ok(1);
    }
    // Unregister with nothing stored (`changed == false` for a removal) is
    // the unknown missing-remove outcome: return no value.
    state.push(Val::Bool(changed));
    Ok(1)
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

fn contains_callback(state: &mut LuaState, registry: Val, key: &str, callback: Val) -> bool {
    let mut index = 1;
    loop {
        let list = table_get(state, registry, key);
        let existing = callback_at(state, list, index);
        if matches!(existing, Val::Nil) {
            return false;
        }
        if existing == callback {
            return true;
        }
        index += 1;
    }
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
    if result.is_ok() {
        table_set(state, registry, key, replacement);
    }
    state.top = saved_top;
    result
}

pub fn register_event_callback(state: &mut LuaState) -> LuaResult<u32> {
    let (event, callback) = arguments(
        state,
        "RegisterEventCallback Attempt to register unknown event",
        false,
    )?;
    if STRICT_CALLBACKS && callback_denied_on_register(state, &event)? {
        return push_denied(state);
    }
    let registry = registry_table_or_create(state, REGISTRY_KEY);
    let existed = replace_callbacks(state, registry, &event, callback, true)?;
    push_result(state, &event, !existed, true)
}

pub fn unregister_event_callback(state: &mut LuaState) -> LuaResult<u32> {
    let (event, callback) = arguments(
        state,
        "UnregisterEventCallback Attempt to register unknown event",
        false,
    )?;
    if STRICT_CALLBACKS && callback_event_restricted(state, &event)? {
        return push_denied(state);
    }
    let registry = registry_table_or_create(state, REGISTRY_KEY);
    if STRICT_CALLBACKS && !contains_callback(state, registry, &event, callback) {
        return Ok(0);
    }
    let existed = replace_callbacks(state, registry, &event, callback, false)?;
    push_result(state, &event, existed, false)
}

fn unit_list(state: &mut LuaState, registry: Val, event: &str) -> Val {
    let units = table_get(state, registry, event);
    if matches!(units, Val::Table(_)) {
        return units;
    }
    let units = create_table(state);
    let _ = table_set(state, registry, event, units);
    units
}

fn read_unit_callback_unit(state: &LuaState) -> LuaResult<String> {
    let unit = stack_val(state, 3);
    // Simulator policy: one nonempty unit token, without aliases or lists.
    if !matches!(unit, Val::Str(_)) {
        return Err(runtime_error("unit must be a nonempty string"));
    }
    let unit = val_to_string(state, unit).unwrap_or_default();
    if unit.is_empty() {
        return Err(runtime_error("unit must be a nonempty string"));
    }
    Ok(unit)
}

fn update_unit_callback(state: &mut LuaState, add: bool) -> LuaResult<u32> {
    let message = if add {
        "RegisterUnitEventCallback Attempt to register unknown event"
    } else {
        "UnregisterUnitEventCallback Attempt to unregister unknown event"
    };
    let (event, callback) = arguments(state, message, true)?;
    let unit = read_unit_callback_unit(state)?;
    if STRICT_CALLBACKS && callback_unit_denied(state, &event, add)? {
        return push_denied(state);
    }
    let registry = registry_table_or_create(state, UNIT_REGISTRY_KEY);
    let units = unit_list(state, registry, &event);
    if STRICT_CALLBACKS && add && contains_callback(state, units, &unit, callback) {
        return push_result(state, &event, false, false);
    }
    if STRICT_CALLBACKS && !add && !contains_callback(state, units, &unit, callback) {
        return Ok(0);
    }
    let existed = replace_callbacks(state, units, &unit, callback, add)?;
    push_result(state, &event, add != existed, false)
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

/// One registered callback against the shared balances. A refused one is lost.
fn call_callback(state: &mut LuaState, callback: Val, args: &[Val]) -> Result<(), Val> {
    let Some(invoke) = container_invoker(state, callback) else {
        return run_script(state, callback, |state| {
            protected_call_state(state, callback, args).map(drop)
        })
        .unwrap_or(Ok(()));
    };
    let contained = function_container_data(state, callback).map_or(invoke, |data| data.2);
    let mut container_args = Vec::with_capacity(args.len() + 1);
    container_args.push(callback);
    container_args.extend_from_slice(args);
    run_script(state, contained, |state| {
        protected_call_state(state, invoke, &container_args).map(drop)
    })
    .unwrap_or(Ok(()))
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
        let result = call_callback(state, callback, args);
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
