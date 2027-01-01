use crate::lua_api::methods::borrow_state;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

/// INFERRED host-owned encounter policy snapshot; no encounter mechanics inferred.
#[derive(Debug, Default)]
pub struct EncounterPolicy {
    pub limiting_resurrections: bool,
    pub suppressing_release: bool,
    pub show_timeline: bool,
}

pub fn is_encounter_in_progress(state: &mut LuaState) -> LuaResult<u32> {
    let encounter_in_progress = borrow_state(state)?.world.encounter_in_progress;
    state.push(Val::Bool(encounter_in_progress));
    Ok(1)
}
