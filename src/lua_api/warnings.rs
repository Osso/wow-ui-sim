//! Client warning queue and nested operation buffering.

use crate::lua_api::methods::{create_string, state_handle};
use crate::lua_api::script_helpers::{current_traceback, fire_named_event_state};
use rilua::LuaResult;
use rilua::vm::state::LuaState;

const MAX_WARNINGS_PER_FRAME: usize = 100;

impl crate::lua_api::SimState {
    pub(crate) fn queue_warning(&mut self, message: impl Into<String>) {
        self.pending_warnings.push(message.into());
    }

    fn record_lua_warning(&mut self, message: String) {
        match self
            .lua_warnings
            .iter_mut()
            .find(|(seen, _)| *seen == message)
        {
            Some((_, count)) => *count += 1,
            None => self.lua_warnings.push((message, 1)),
        }
    }

    pub(crate) fn queue_operation_warning(&mut self, message: impl Into<String>) {
        match self.warning_operations.last_mut() {
            Some(current) => current.push(message.into()),
            None => self.pending_warnings.push(message.into()),
        }
    }

    pub fn begin_warning_operation(&mut self) {
        self.warning_operations.push(Vec::new());
    }

    pub fn finish_warning_operation(&mut self) {
        let Some(messages) = self.warning_operations.pop() else {
            return;
        };
        self.pending_warnings.extend(messages);
    }
}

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

/// The message of an error inside the error handler: it goes to `LUA_WARNING`, and the handler is
/// not called again. VERIFIED (answer 408): Retail, PTR, Forever and Mists.
pub(crate) fn report_error_handler_failure_state(state: &mut LuaState, message: String) {
    if let Ok(handle) = state_handle(state) {
        let mut sim = handle.borrow_mut();
        sim.record_lua_warning(message.clone());
        sim.queue_warning(message);
    }
}

pub(crate) fn queue_operation_warning_state(state: &mut LuaState, message: impl Into<String>) {
    if let Ok(handle) = state_handle(state) {
        handle.borrow_mut().queue_operation_warning(message);
    }
}

pub(crate) fn queue_warning_state(state: &mut LuaState, message: impl Into<String>) {
    if let Ok(handle) = state_handle(state) {
        handle.borrow_mut().queue_warning(message);
    }
}

/// An XML `<Scripts>` element that the object does not take.
pub(crate) fn queue_unknown_script_element_state(state: &mut LuaState, owner: &str, handler: &str) {
    let prefix = if crate::xml::runtime().bare_script_warning {
        ""
    } else {
        "Frame "
    };
    queue_warning_state(
        state,
        format!("{prefix}{owner}: Unknown script element {handler}"),
    );
}

pub(crate) fn begin_warning_operation_state(state: &mut LuaState) -> LuaResult<()> {
    state_handle(state)?.borrow_mut().begin_warning_operation();
    Ok(())
}

pub(crate) fn finish_warning_operation_state(state: &mut LuaState) -> LuaResult<()> {
    state_handle(state)?.borrow_mut().finish_warning_operation();
    Ok(())
}

/// Deliver at most one client-frame's warnings, then discard the rest of that
/// frame's queue. Event delivery runs outside any state borrow.
pub(crate) fn drain_pending_warnings_state(state: &mut LuaState) -> LuaResult<()> {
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
