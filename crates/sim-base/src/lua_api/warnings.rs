//! Client warning queue and nested operation buffering.

use crate::lua_api::methods::state_handle;
use rilua::vm::state::LuaState;

impl crate::lua_api::SimState {
    pub fn queue_warning(&mut self, message: impl Into<String>) {
        self.pending_warnings.push(message.into());
    }

    pub fn record_lua_warning(&mut self, message: String) {
        match self
            .lua_warnings
            .iter_mut()
            .find(|(seen, _)| *seen == message)
        {
            Some((_, count)) => *count += 1,
            None => self.lua_warnings.push((message, 1)),
        }
    }

    pub fn queue_operation_warning(&mut self, message: impl Into<String>) {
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

/// The message of an error inside the error handler: it goes to `LUA_WARNING`, and the handler is
/// not called again. VERIFIED (answer 408): Retail, PTR, Forever and Mists.
pub(crate) fn report_error_handler_failure_state(state: &mut LuaState, message: String) {
    if let Ok(handle) = state_handle(state) {
        let mut sim = handle.borrow_mut();
        sim.record_lua_warning(message.clone());
        sim.queue_warning(message);
    }
}

pub fn queue_operation_warning_state(state: &mut LuaState, message: impl Into<String>) {
    if let Ok(handle) = state_handle(state) {
        handle.borrow_mut().queue_operation_warning(message);
    }
}

pub fn queue_warning_state(state: &mut LuaState, message: impl Into<String>) {
    if let Ok(handle) = state_handle(state) {
        handle.borrow_mut().queue_warning(message);
    }
}

/// An XML `<Scripts>` element that the object does not take.
pub fn queue_unknown_script_element_state(state: &mut LuaState, owner: &str, handler: &str) {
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
