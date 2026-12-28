//! Environment-local ordinary global event callbacks.
//!
//! W25–26: Retail, PTR and Forever share frame eligibility. Only MINIMAP_PING and
//! COMBAT_LOG_EVENT_UNFILTERED use the host restriction gate (cleanroom
//! answer 2026-12-16): a denied registration returns one false and stores
//! nothing, so it never delivers. Other restricted callback events refuse tainted
//! callers the same way; secure callers get true and receive them (item 59).
//! Every other register or unregister call returns true, also when it changes nothing
//! (clean-room 411; the lists are in `event_callback_lists`). PTR uses the same restriction
//! model (INFERRED). Mists has the same fixed name set without the four CLASS_TALENTS names
//! (clean-room 406); Era and Anniversary are INFERRED as Mists.

use crate::event::is_restricted_event;
use crate::event::valid_events::{callback_eligible, callback_event_gated};
use crate::lua_api::event_callback_lists::{self, CallbackList, is_event_callback};
#[cfg(not(classic_client_api))]
use crate::lua_api::methods::borrow_state;
use crate::lua_api::methods::val_to_string;
use crate::lua_api::taint::runtime_error_with_taint;
use crate::lua_bridge::stack_val;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val, runtime_error};

fn event_name(state: &LuaState, message: &str, unit: bool) -> LuaResult<String> {
    let value = stack_val(state, 1);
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
    if !is_event_callback(state, callback) {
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

/// The simulator has no restriction state on the Classic clients.
#[cfg(classic_client_api)]
pub(crate) fn callback_event_restricted(_state: &LuaState, _event: &str) -> LuaResult<bool> {
    Ok(false)
}

#[cfg(not(classic_client_api))]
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

fn push_result(state: &mut LuaState, event: &str) -> LuaResult<u32> {
    let refused = restricted_for_caller(state, event) && !callback_event_gated(event);
    state.push(Val::Bool(!refused));
    Ok(1)
}

fn global_list<'a>(event: &'a str, unit: Option<&'a str>) -> CallbackList<'a> {
    CallbackList {
        event,
        frame: Val::Nil,
        unit,
    }
}

pub fn register_event_callback(state: &mut LuaState) -> LuaResult<u32> {
    let (event, callback) = arguments(
        state,
        "RegisterEventCallback Attempt to register unknown event",
        false,
    )?;
    if callback_denied_on_register(state, &event)? {
        return push_denied(state);
    }
    event_callback_lists::register(state, &global_list(&event, None), callback);
    push_result(state, &event)
}

pub fn unregister_event_callback(state: &mut LuaState) -> LuaResult<u32> {
    let (event, callback) = arguments(
        state,
        "UnregisterEventCallback Attempt to register unknown event",
        false,
    )?;
    if callback_event_restricted(state, &event)? {
        return push_denied(state);
    }
    event_callback_lists::unregister(state, &global_list(&event, None), callback);
    push_result(state, &event)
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
    if callback_unit_denied(state, &event, add)? {
        return push_denied(state);
    }
    let list = global_list(&event, Some(&unit));
    if add {
        event_callback_lists::register(state, &list, callback);
    } else {
        event_callback_lists::unregister(state, &list, callback);
    }
    push_result(state, &event)
}

pub fn register_unit_event_callback(state: &mut LuaState) -> LuaResult<u32> {
    update_unit_callback(state, true)
}

pub fn unregister_unit_event_callback(state: &mut LuaState) -> LuaResult<u32> {
    update_unit_callback(state, false)
}
