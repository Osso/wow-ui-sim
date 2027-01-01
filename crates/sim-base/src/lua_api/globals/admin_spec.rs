use super::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::borrow_state;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

/// The stock talent window shows the config of this event, not the active one.
pub fn publish_active_config(state: &mut LuaState, previous_config: i32) -> LuaResult<()> {
    let config = borrow_state(state)?.talents.active_config_id;
    if config == previous_config {
        return Ok(());
    }
    let config = Val::Num(config.into());
    dispatch_event_now(state, "ACTIVE_COMBAT_CONFIG_CHANGED", &[config])
}
