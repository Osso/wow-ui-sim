//! INFERRED host-supplied class trainer rows; native evidence is pending as R88cb.

use crate::c_api::tooltip_getter_args::slot_number;
use crate::lua_api::globals::missing_surface::tooltip_info::tooltip_for_spell;
use crate::lua_api::methods::borrow_state;
use rilua::LuaResult;
use rilua::Val;
use rilua::vm::state::LuaState;
pub use sim_base::c_api::trainer_service::TrainerAbilityRequirement;
pub use sim_base::c_api::trainer_service::TrainerService;
pub use sim_base::c_api::trainer_service::TrainerServiceType;
pub use sim_base::c_api::trainer_service::TrainerSkillRequirement;
pub use sim_base::c_api::trainer_service::TrainerState;
pub use sim_base::c_api::trainer_service::TrainerType;
use sim_items::c_api::trainer_service::TRAINER_SERVICE_USAGE;
pub(crate) use sim_items::c_api::trainer_service::get_greeting;
#[cfg(ptr_forever_api)]
pub(crate) use sim_items::c_api::trainer_service::register_admin;
#[cfg(ptr_forever_api)]
pub(crate) use sim_items::c_api::trainer_service::register_trainer_namespace;
pub(crate) use sim_items::c_api::trainer_service::set_greeting;

pub(crate) fn get_trainer_service_tooltip(state: &mut LuaState) -> LuaResult<u32> {
    let index = slot_number(state, 1, TRAINER_SERVICE_USAGE)?;
    let spell_id = borrow_state(state)?
        .trainer
        .service_at(index)
        .map(|service| service.spell_id);
    let tooltip = spell_id
        .filter(|spell_id| *spell_id > 0)
        .map(|spell_id| tooltip_for_spell(state, spell_id))
        .unwrap_or(Val::Nil);
    state.push(tooltip);
    Ok(1)
}
