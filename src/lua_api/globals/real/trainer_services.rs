use crate::c_api::trainer_service::get_greeting;
use crate::lua_api::methods::borrow_state;
use crate::lua_api::methods::create_string;
use crate::lua_bridge::table_set_rust_fn_static;
use crate::spell_description_resolver::resolve_spell_description;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};
use sim_items::lua_api::globals::real::trainer_services::TrainerGlobal;
use sim_items::lua_api::globals::real::trainer_services::buy_trainer_service;
use sim_items::lua_api::globals::real::trainer_services::close_trainer;
use sim_items::lua_api::globals::real::trainer_services::get_num_trainer_services;
use sim_items::lua_api::globals::real::trainer_services::get_trainer_selection_index;
use sim_items::lua_api::globals::real::trainer_services::get_trainer_service_ability_req;
use sim_items::lua_api::globals::real::trainer_services::get_trainer_service_cost;
use sim_items::lua_api::globals::real::trainer_services::get_trainer_service_icon;
use sim_items::lua_api::globals::real::trainer_services::get_trainer_service_info;
use sim_items::lua_api::globals::real::trainer_services::get_trainer_service_item_link;
use sim_items::lua_api::globals::real::trainer_services::get_trainer_service_level_req;
use sim_items::lua_api::globals::real::trainer_services::get_trainer_service_num_ability_req;
use sim_items::lua_api::globals::real::trainer_services::get_trainer_service_skill_line;
use sim_items::lua_api::globals::real::trainer_services::get_trainer_service_skill_req;
use sim_items::lua_api::globals::real::trainer_services::get_trainer_service_step_index;
use sim_items::lua_api::globals::real::trainer_services::get_trainer_service_type_filter;
use sim_items::lua_api::globals::real::trainer_services::get_trainer_tradeskill_rank_values;
use sim_items::lua_api::globals::real::trainer_services::is_tradeskill_trainer;
use sim_items::lua_api::globals::real::trainer_services::select_trainer_service;
use sim_items::lua_api::globals::real::trainer_services::service_from_stack;
use sim_items::lua_api::globals::real::trainer_services::set_trainer_service_type_filter;

const TRAINER_GLOBALS: &[TrainerGlobal] = &[
    ("BuyTrainerService", buy_trainer_service),
    ("CloseTrainer", close_trainer),
    ("GetNumTrainerServices", get_num_trainer_services),
    ("GetTrainerSelectionIndex", get_trainer_selection_index),
    (
        "GetTrainerServiceAbilityReq",
        get_trainer_service_ability_req,
    ),
    ("GetTrainerServiceCost", get_trainer_service_cost),
    (
        "GetTrainerServiceDescription",
        get_trainer_service_description,
    ),
    ("GetTrainerGreetingText", get_greeting),
    ("GetTrainerServiceIcon", get_trainer_service_icon),
    ("GetTrainerServiceItemLink", get_trainer_service_item_link),
    ("GetTrainerServiceInfo", get_trainer_service_info),
    ("GetTrainerServiceLevelReq", get_trainer_service_level_req),
    (
        "GetTrainerServiceNumAbilityReq",
        get_trainer_service_num_ability_req,
    ),
    ("GetTrainerServiceSkillLine", get_trainer_service_skill_line),
    ("GetTrainerServiceSkillReq", get_trainer_service_skill_req),
    (
        "GetTrainerServiceTypeFilter",
        get_trainer_service_type_filter,
    ),
    ("GetTrainerServiceStepIndex", get_trainer_service_step_index),
    (
        "GetTrainerTradeskillRankValues",
        get_trainer_tradeskill_rank_values,
    ),
    ("IsTradeskillTrainer", is_tradeskill_trainer),
    ("SelectTrainerService", select_trainer_service),
    (
        "SetTrainerServiceTypeFilter",
        set_trainer_service_type_filter,
    ),
];

pub(crate) fn register_legacy_globals(state: &mut LuaState) -> LuaResult<()> {
    for (name, function) in TRAINER_GLOBALS {
        table_set_rust_fn_static(state, state.global, name, *function)?;
    }
    Ok(())
}

fn get_trainer_service_description(state: &mut LuaState) -> LuaResult<u32> {
    let spell_id =
        service_from_stack(state)?.and_then(|service| u32::try_from(service.spell_id).ok());
    let description = match spell_id {
        Some(spell_id) => resolve_spell_description(&*borrow_state(state)?, spell_id),
        None => String::new(),
    };
    let description = if description.is_empty() {
        Val::Nil
    } else {
        create_string(state, &description)
    };
    state.push(description);
    Ok(1)
}
