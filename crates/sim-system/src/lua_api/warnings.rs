//! Client warning queue and nested operation buffering.

use crate::lua_api::methods::{create_string, state_handle};
use crate::lua_api::script_helpers::{current_traceback, fire_named_event_state};
use rilua::LuaResult;
use rilua::vm::state::LuaState;
pub(crate) use sim_base::lua_api::warnings::queue_operation_warning_state;

const MAX_WARNINGS_PER_FRAME: usize = 100;

/// Report a callback error as the client does for `secureexecuterange`: queue a
/// `LUA_WARNING` with the stack after the unwind, without the error handler.
pub(crate) fn report_callback_warning_state(state: &mut LuaState, message: String) {
    let stack = current_traceback(state).unwrap_or_default();
    let stack = stack.strip_prefix("stack traceback:").unwrap_or(&stack);
    let text = format!(
        "{message}\n|cffffd200Stack:|r\n{}",
        stack.trim_start_matches('\n')
    );
    if let Ok(handle) = state_handle(state) {
        let mut sim = handle.borrow_mut();
        sim.record_lua_warning(message);
        sim.queue_warning(text);
    }
}

pub fn begin_warning_operation_state(state: &mut LuaState) -> LuaResult<()> {
    state_handle(state)?.borrow_mut().begin_warning_operation();
    Ok(())
}

pub fn finish_warning_operation_state(state: &mut LuaState) -> LuaResult<()> {
    state_handle(state)?.borrow_mut().finish_warning_operation();
    Ok(())
}

/// Deliver at most one client-frame's warnings, then discard the rest of that
/// frame's queue. Event delivery runs outside any state borrow.
pub fn drain_pending_warnings_state(state: &mut LuaState) -> LuaResult<()> {
    let messages: Vec<String> = {
        let handle = state_handle(state)?;
        let mut sim = handle.borrow_mut();
        let mut pending = std::mem::take(&mut sim.pending_warnings);
        pending.truncate(MAX_WARNINGS_PER_FRAME);
        pending
    };
    for message in messages {
        let value = create_string(state, &message);
        fire_named_event_state(state, "LUA_WARNING", &[value]);
    }
    Ok(())
}
