pub mod script_support;
use crate::lua_api::methods::borrow_state;
use rilua::LuaResult;
use rilua::vm::state::LuaState;
pub(crate) use script_support::client_has_script;

/// Restricted events are closed to addon code only; secure `Blizzard_CombatLogProcessor.lua:21-23`
/// registers them. The Classic clients restrict nothing.
pub fn callback_denied(state: &LuaState, event: &str) -> LuaResult<bool> {
    if !crate::event::valid_events::STRICT_CALLBACKS
        || !crate::event::is_restricted_event(event)
        || !crate::lua_api::taint::is_active_stack_tainted(state)
    {
        return Ok(false);
    }
    Ok(event != "MINIMAP_PING"
        || crate::c_api::restricted_actions::chat_restrictions_enabled(&*borrow_state(state)?))
}
