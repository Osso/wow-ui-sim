//! The texts of an error value: one for the error handler, one for the simulator record.
//!
//! VERIFIED (clean-room answer 410, Retail, PTR, Forever and Mists): the client gives the error
//! handler one string without stack text, the same for scripts, events, timers, file load and
//! `securecallfunction`.

use rilua::Val;
use rilua::vm::closure::Closure;
use rilua::vm::debug_info::getfuncname;
use rilua::vm::state::LuaState;

use crate::client_profile::ACTIVE;
use crate::lua_api::methods::{
    borrow_state, call_function_state, extract_frame_id, table_get_static,
};

const UNKNOWN_ERROR: &str = "UNKNOWN ERROR";

/// The message for the error handler, while the failed frames are on the stack.
pub(crate) fn handler_message(state: &LuaState, error: Val) -> String {
    name_raising_object(state, message_text(state, error))
}

/// The client text of an error value, without the object name for `*:`. A number has no position
/// here: `error(42)` gives a string. Such a number is text on Mists (VERIFIED); INFERRED: the
/// same on the other old engines (Wrath, Era, Anniversary).
pub(crate) fn message_text(state: &LuaState, error: Val) -> String {
    let hides_number = matches!(error, Val::Num(_)) && ACTIVE.shares_retail_12_api();
    plain_text(state, error)
        .filter(|_| !hides_number)
        .unwrap_or_else(|| UNKNOWN_ERROR.to_string())
}

/// The text of a string or a number. The bytes of a Lua string need not be UTF-8.
fn plain_text(state: &LuaState, value: Val) -> Option<String> {
    match value {
        Val::Str(text) => {
            let text = state.gc.string_arena.get(text)?;
            Some(String::from_utf8_lossy(text.data()).into_owned())
        }
        Val::Num(_) => Some(value.to_string()),
        _ => None,
    }
}

/// The record text of an error value. It names the type of a value that the client hides.
pub(crate) fn record_text(state: &LuaState, error: Val) -> String {
    plain_text(state, error).unwrap_or_else(|| format!("script error ({})", error.type_name()))
}

/// The record text with the object name and the stack traceback of the running frames.
pub(crate) fn error_with_traceback(state: &mut LuaState, error: Val) -> String {
    let text = record_text(state, error);
    let description = name_raising_object(state, text.clone());
    let message = match error {
        Val::Str(_) if description == text => error,
        _ => Val::Str(state.gc.intern_string(description.as_bytes())),
    };
    let debug = table_get_static(state, Val::Table(state.global), "debug");
    let traceback = table_get_static(state, debug, "traceback");
    match call_function_state(state, traceback, &[message]) {
        Ok(value) => plain_text(state, value).unwrap_or(description),
        Err(_) => description,
    }
}

/// Put the name of the object whose function raised the error in place of the `*` of `*:`.
fn name_raising_object(state: &LuaState, message: String) -> String {
    let Some(index) = message.find("*:") else {
        return message;
    };
    let Some(label) = raising_object(state).and_then(|object| object_label(state, object)) else {
        return message;
    };
    format!("{}{label}{}", &message[..index], &message[index + 1..])
}

/// VERIFIED (answer 410): the first local of the raising function, if the source name of this
/// function starts with `*` or if it was called as a method. After `error()` the raising function
/// is `error` itself (INFERRED), so the `*` stays.
fn raising_object(state: &LuaState) -> Option<Val> {
    let frame = &state.call_stack[state.ci];
    let Val::Function(function) = state.stack_get(frame.func) else {
        return None;
    };
    let Some(Closure::Lua(closure)) = state.gc.closures.get(function) else {
        return None;
    };
    let pc = frame.saved_pc.saturating_sub(1);
    let has_local = closure
        .proto
        .local_vars
        .iter()
        .any(|local| local.start_pc as usize <= pc && pc < local.end_pc as usize);
    let is_method = || {
        getfuncname(state, state.ci, &state.gc.string_arena)
            .is_some_and(|(kind, _)| kind == "method")
    };
    (has_local && (closure.proto.source.starts_with('*') || is_method()))
        .then(|| state.stack_get(frame.base))
}

/// The global name of a frame, or its object type.
fn object_label(state: &LuaState, value: Val) -> Option<String> {
    let id = extract_frame_id(state, value)?;
    let sim = borrow_state(state).ok()?;
    let frame = sim.widgets.get(id)?;
    if let Some(name) = frame.name.as_deref().filter(|name| !name.is_empty()) {
        return Some(name.to_string());
    }
    if matches!(frame.widget_type, crate::widget::WidgetType::WorldFrame) {
        return Some("Frame".to_string());
    }
    Some(
        frame
            .object_type_name
            .clone()
            .unwrap_or_else(|| frame.widget_type.as_str().to_string()),
    )
}
