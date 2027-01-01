use rilua::LuaResult;
use rilua::vm::state::LuaState;

pub fn pet_assist_mode(state: &mut LuaState) -> LuaResult<u32> {
    let has_pet = {
        let mut sim = crate::lua_api::methods::borrow_state_mut(state)?;
        if sim.pet.icon.is_none() {
            false
        } else {
            sim.pet.reaction = 3;
            true
        }
    };
    if has_pet {
        crate::lua_api::script_helpers::fire_named_event_state(state, "PET_BAR_UPDATE", &[]);
    }
    Ok(0)
}
