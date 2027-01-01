//! State-backed stable APIs; Camelot read data is isolated from other profiles.

pub mod active_list;
#[cfg(modern_retail_api)]
pub mod forever;
pub mod pet_spec_infos;
use crate::event::Event;
use crate::lua_api::methods::borrow_state_mut;
use rilua::LuaResult;
use rilua::vm::state::LuaState;

pub fn close_pet_stables(state: &mut LuaState) -> LuaResult<u32> {
    let mut sim = borrow_state_mut(state)?;
    sim.pet_stables_open = false;
    sim.events.push(Event {
        name: "PET_STABLE_CLOSED".to_string(),
        args: Vec::new(),
    });
    Ok(0)
}
