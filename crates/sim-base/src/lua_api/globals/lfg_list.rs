use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

/// Send the event to every listener. The stack keeps the arguments alive, because the
/// first listener can start a collection.
pub fn fire_event_with_args(
    state: &mut LuaState,
    event_name: &str,
    args: Vec<Val>,
) -> LuaResult<()> {
    let saved_top = state.top;
    for &arg in &args {
        state.push(arg);
    }
    let result = dispatch_event_now(state, event_name, &args);
    state.top = saved_top;
    result
}
