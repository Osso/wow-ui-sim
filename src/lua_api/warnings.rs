//! Client warning queue and nested operation buffering.

use crate::lua_api::methods::{create_string, state_handle};
use crate::lua_api::script_helpers::fire_named_event_state;
use rilua::LuaResult;
use rilua::vm::state::LuaState;

const MAX_WARNINGS_PER_FRAME: usize = 100;

impl crate::lua_api::SimState {
    pub(crate) fn queue_warning(&mut self, message: impl Into<String>) {
        self.pending_warnings.push(message.into());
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
