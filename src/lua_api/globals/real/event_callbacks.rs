//! Environment-local ordinary global event callbacks.
//!
//! VERIFIED (Retail and Forever, clean-room answer 648): an insecure caller gets false for the
//! restricted events and changes nothing; for `MINIMAP_PING` only while the setting
//! `addonChatRestrictionsEnabled` is on. Every other register or unregister call returns true, also
//! when it changes nothing (clean-room 411; the lists are in `event_callback_lists`). PTR INFERRED.
//! Mists has the same fixed name set without the four CLASS_TALENTS names (clean-room 406); Era and
//! Anniversary are INFERRED as Mists.

use crate::event::valid_events::callback_eligible;
use crate::lua_api::event_callback_lists::{self, CallbackList, is_event_callback};
use crate::lua_api::frame::methods::text_attribute_event::callback_denied;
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

fn push_denied(state: &mut LuaState) -> LuaResult<u32> {
    state.push(Val::Bool(false));
    Ok(1)
}

fn push_accepted(state: &mut LuaState) -> LuaResult<u32> {
    state.push(Val::Bool(true));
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
    if callback_denied(state, &event)? {
        return push_denied(state);
    }
    event_callback_lists::register(state, &global_list(&event, None), callback);
    push_accepted(state)
}

pub fn unregister_event_callback(state: &mut LuaState) -> LuaResult<u32> {
    let (event, callback) = arguments(
        state,
        "UnregisterEventCallback Attempt to register unknown event",
        false,
    )?;
    if callback_denied(state, &event)? {
        return push_denied(state);
    }
    event_callback_lists::unregister(state, &global_list(&event, None), callback);
    push_accepted(state)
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
    if callback_denied(state, &event)? {
        return push_denied(state);
    }
    let list = global_list(&event, Some(&unit));
    if add {
        event_callback_lists::register(state, &list, callback);
    } else {
        event_callback_lists::unregister(state, &list, callback);
    }
    push_accepted(state)
}

pub fn register_unit_event_callback(state: &mut LuaState) -> LuaResult<u32> {
    update_unit_callback(state, true)
}

pub fn unregister_unit_event_callback(state: &mut LuaState) -> LuaResult<u32> {
    update_unit_callback(state, false)
}
