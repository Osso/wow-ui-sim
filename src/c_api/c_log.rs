//! Client log messages use the simulator's console sink.

use crate::c_api::ensure_namespace;
use crate::lua_api::methods::borrow_state_mut;
use crate::lua_bridge::{FromStack, table_set_rust_fn_static};
use rilua::LuaResult;
use rilua::vm::state::LuaState;

pub(crate) fn register(state: &mut LuaState) -> LuaResult<()> {
    let namespace = ensure_namespace(state, "C_Log")?;
    table_set_rust_fn_static(state, namespace, "LogMessage", log_message)
}

pub(crate) fn register_classic(state: &mut LuaState) -> LuaResult<()> {
    use crate::client_profile::{ACTIVE, ClientProfile};
    if !matches!(
        ACTIVE,
        ClientProfile::Mists | ClientProfile::Era | ClientProfile::Anniversary
    ) {
        return Ok(());
    }
    register_error_sink(state)
}

pub(crate) fn register_error_sink(state: &mut LuaState) -> LuaResult<()> {
    register(state)?;
    let namespace = ensure_namespace(state, "C_Log")?;
    table_set_rust_fn_static(state, namespace, "LogErrorMessage", log_message)?;
    table_set_rust_fn_static(state, namespace, "LogWarningMessage", log_message)?;
    table_set_rust_fn_static(
        state,
        namespace,
        "LogMessageWithPriority",
        log_message_with_priority,
    )
}

/// `LogPriority` of LogConstantsDocumentation.lua. INFERRED: each priority reaches the console.
fn log_message_with_priority(state: &mut LuaState) -> LuaResult<u32> {
    i32::from_stack(state, 1)?;
    let message = String::from_stack(state, 2)?;
    borrow_state_mut(state)?.console_output.push(message);
    Ok(0)
}

fn log_message(state: &mut LuaState) -> LuaResult<u32> {
    let message = String::from_stack(state, 1)?;
    borrow_state_mut(state)?.console_output.push(message);
    Ok(0)
}
