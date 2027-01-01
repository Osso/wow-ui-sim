use crate::lua_api::methods::borrow_state_mut;
use rilua::LuaResult;
use rilua::vm::state::LuaState;
pub(crate) use sim_base::lua_api::client_events::signal;
pub(crate) use sim_base::lua_api::client_events::signal_rooted;

/// Signal the events that were queued before this call, oldest first. An event
/// that a listener queues waits for the next call, so one delivery always ends.
pub fn deliver_queued(state: &mut LuaState) -> LuaResult<()> {
    let batch = borrow_state_mut(state)?.events.drain();
    for event in batch {
        signal(state, &event.name, &event.args)?;
    }
    Ok(())
}
