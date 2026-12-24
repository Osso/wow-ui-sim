//! Mail commands settle synchronously in the simulator.
use crate::c_api::ensure_namespace;
use crate::client_profile::ACTIVE;
use crate::lua_api::methods::{borrow_state, borrow_state_mut};
use crate::lua_bridge::table_set_rust_fn_static;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
mod crafting_order;

pub(crate) fn register(state: &mut LuaState) -> LuaResult<()> {
    // Mists, Era and Anniversary MailInfoDocumentation.lua:25.
    if !ACTIVE.ships_api_documentation() {
        return Ok(());
    }
    // Retail and Forever MailInfoDocumentation.lua:51–57.
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    crafting_order::register(state)?;
    let ns = ensure_namespace(state, "C_Mail")?;
    table_set_rust_fn_static(state, ns, "IsCommandPending", is_command_pending)
}

fn is_command_pending(state: &mut LuaState) -> LuaResult<u32> {
    let pending = borrow_state(state)?.player.mail_command_pending;
    state.push(Val::Bool(pending));
    Ok(1)
}

/// INFERRED: a synchronous retrieval is pending until its notifications return.
pub(crate) fn execute_retrieval(
    state: &mut LuaState,
    command: impl FnOnce(&mut LuaState) -> LuaResult<u32>,
) -> LuaResult<u32> {
    let previous = std::mem::replace(
        &mut borrow_state_mut(state)?.player.mail_command_pending,
        true,
    );
    let result = command(state);
    borrow_state_mut(state)?.player.mail_command_pending = previous;
    result
}
