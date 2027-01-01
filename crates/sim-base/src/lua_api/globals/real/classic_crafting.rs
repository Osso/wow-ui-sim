use crate::c_api::classic_professions::Making;
use crate::lua_api::SimState;
use crate::lua_api::methods::borrow_state;
use crate::lua_api::methods::borrow_state_mut;
use crate::lua_api::script_helpers::fire_named_event_state;
use rilua::LuaResult;
use rilua::vm::state::LuaState;

/// The stock frame puts the remaining count in its box on this event.
pub fn publish_repeat_count(state: &mut LuaState) {
    fire_named_event_state(state, "UPDATE_TRADESKILL_RECAST", &[]);
}

pub fn making(sim: &SimState, cast_id: u32) -> Option<Making> {
    let making = sim.classic_professions.making;
    making.filter(|making| making.cast_id == cast_id)
}

/// The player cancelled the cast: the request is over. INFERRED: this is a native end of a request,
/// which sends the event (clean room request 635).
pub fn cancel(state: &mut LuaState, cast_id: u32) -> LuaResult<()> {
    if making(&*borrow_state(state)?, cast_id).is_some() {
        borrow_state_mut(state)?.classic_professions.making = None;
        publish_repeat_count(state);
    }
    Ok(())
}
