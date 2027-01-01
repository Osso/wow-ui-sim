//! Supplied pet action-bar slot projection for rich tooltips.

use crate::c_api::tooltip_getter_args::slot_number;
use crate::lua_api::globals::missing_surface::tooltip_info::tooltip_for_spell;
use crate::lua_api::methods::borrow_state;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};
use sim_items::c_api::c_tooltip_info_pet_action::USAGE;
use sim_items::c_api::c_tooltip_info_pet_action::tooltip_for_command;

pub(crate) fn get_pet_action(state: &mut LuaState) -> LuaResult<u32> {
    let slot = slot_number(state, 1, USAGE)?;
    let (spell_id, command) = {
        let sim = borrow_state(state)?;
        let action = usize::try_from(slot)
            .ok()
            .and_then(|slot| slot.checked_sub(1))
            .and_then(|index| sim.pet_actions.get(index))
            .filter(|action| action.has_action);
        let spell_id = action.and_then(|slot| slot.spell_id).filter(|id| *id != 0);
        let command = action.and_then(|slot| slot.forever_command_strings());
        (spell_id, command)
    };
    let tooltip = match (spell_id, command) {
        (Some(id), _) => tooltip_for_spell(state, id),
        (_, Some((title, body))) => tooltip_for_command(state, title, body),
        _ => Val::Nil,
    };
    state.push(tooltip);
    Ok(1)
}
