use super::methods::borrow_state;
use rilua::LuaResult;
use rilua::vm::state::{DEFAULT_WATCHDOG_DISPATCH_INTERVAL, LuaState};
use sim_base::lua_api::execution_budget::limit;
use std::time::Duration;

/// Run a runtime addon load under the long limit, so that a running handler does not time the
/// files that have no scope of their own. The clock of that handler does not stop: after the
/// load, its earlier limit applies to its whole time, the load included (answer 190).
pub fn with_load_watchdog<T>(
    state: &mut LuaState,
    operation: impl FnOnce(&mut LuaState) -> T,
) -> LuaResult<T> {
    let timeout = limit(&*borrow_state(state)?, true);
    state.with_execution_watchdog(timeout, DEFAULT_WATCHDOG_DISPATCH_INTERVAL, |state| {
        Ok(operation(state))
    })
}

/// Run the lines of a macro under a time limit. The VM polls a watchdog only in an owner scope,
/// and the secure code of a macro has no addon owner.
pub fn with_macro_watchdog<T>(
    state: &mut LuaState,
    timeout: Duration,
    operation: impl FnOnce(&mut LuaState) -> LuaResult<T>,
) -> LuaResult<T> {
    state.with_instruction_owner("macro", |state| {
        state.with_execution_watchdog(timeout, DEFAULT_WATCHDOG_DISPATCH_INTERVAL, operation)
    })
}
