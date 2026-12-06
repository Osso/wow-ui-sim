//! Supplied pet action-bar slot projection for rich tooltips.
//! INFERRED from the original PetActionButton hover and GetPetActionInfo.

use crate::lua_api::globals::missing_surface::tooltip_info::tooltip_for_spell_identifier_options;
use crate::lua_api::methods::borrow_state;
use crate::lua_bridge::FromStack;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

pub(crate) fn get_pet_action(state: &mut LuaState) -> LuaResult<u32> {
    let slot = i32::from_stack(state, 1)?;
    let spell_id = {
        let sim = borrow_state(state)?;
        usize::try_from(slot)
            .ok()
            .and_then(|slot| slot.checked_sub(1))
            .and_then(|index| sim.pet_actions.get(index))
            .filter(|action| action.has_action)
            .and_then(|action| action.spell_id)
            .filter(|id| *id != 0)
    };
    let tooltip = spell_id.map_or(Val::Nil, |id| {
        tooltip_for_spell_identifier_options(state, Some(id), false, false, false)
    });
    state.push(tooltip);
    Ok(1)
}
