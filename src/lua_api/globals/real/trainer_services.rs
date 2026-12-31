use crate::c_api::trainer_service::{TrainerService, TrainerServiceType};
use crate::lua_api::methods::{borrow_state, borrow_state_mut, create_string};
use crate::lua_api::script_helpers::fire_named_event_state;
use crate::lua_bridge::{FromStack, table_set_rust_fn_static};
use crate::spell_description_resolver::resolve_spell_description;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

type TrainerGlobal = (&'static str, fn(&mut LuaState) -> LuaResult<u32>);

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
    ("GetTrainerGreetingText", get_trainer_greeting_text),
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

fn get_num_trainer_services(state: &mut LuaState) -> LuaResult<u32> {
    let count = borrow_state(state)?.trainer.visible_service_count();
    state.push(Val::Num(count as f64));
    Ok(1)
}

fn get_trainer_service_info(state: &mut LuaState) -> LuaResult<u32> {
    let service = service_from_stack(state)?;
    push_service_info(state, service.as_ref());
    Ok(6)
}

fn push_service_info(state: &mut LuaState, service: Option<&TrainerService>) {
    let Some(service) = service else {
        for _ in 0..6 {
            state.push(Val::Nil);
        }
        return;
    };
    let name = create_string(state, &service.name);
    let service_type = create_string(state, service.service_type.as_lua_value());
    state.push(name);
    state.push(service_type);
    state.push(Val::Num(service.icon as f64));
    push_optional_number(state, service.required_level.map(f64::from));
    let sub_text = create_string(state, &service.sub_text);
    state.push(sub_text);
    push_service_category(state, service);
}

#[cfg(feature = "client-wowforever")]
fn push_service_category(state: &mut LuaState, service: &TrainerService) {
    push_optional_text(state, service.category.as_deref());
}

#[cfg(not(feature = "client-wowforever"))]
fn push_service_category(state: &mut LuaState, _service: &TrainerService) {
    state.push(Val::Nil);
}

#[cfg(feature = "client-wowforever")]
fn push_optional_text(state: &mut LuaState, text: Option<&str>) {
    match text {
        Some(text) => {
            let value = create_string(state, text);
            state.push(value);
        }
        None => state.push(Val::Nil),
    }
}

fn get_trainer_service_cost(state: &mut LuaState) -> LuaResult<u32> {
    let service = service_from_stack(state)?;
    state.push(Val::Num(
        service.as_ref().map_or(0.0, |service| service.cost as f64),
    ));
    state.push(Val::Bool(
        service.is_some_and(|service| service.is_profession),
    ));
    Ok(2)
}

fn get_trainer_service_icon(state: &mut LuaState) -> LuaResult<u32> {
    let icon = service_from_stack(state)?.map(|service| service.icon);
    push_optional_number(state, icon.map(f64::from));
    Ok(1)
}

/// The greeting is server text; the model has none.
fn get_trainer_greeting_text(state: &mut LuaState) -> LuaResult<u32> {
    let text = create_string(state, "");
    state.push(text);
    Ok(1)
}

/// INFERRED from the classic clients: a service that teaches a spell gives the spell link.
fn get_trainer_service_item_link(state: &mut LuaState) -> LuaResult<u32> {
    let link = service_from_stack(state)?.map(|service| {
        let (spell, name) = (service.spell_id, service.name);
        format!("|cff71d5ff|Hspell:{spell}|h[{name}]|h|r")
    });
    let link = link.map_or(Val::Nil, |link| create_string(state, &link));
    state.push(link);
    Ok(1)
}

fn get_trainer_service_level_req(state: &mut LuaState) -> LuaResult<u32> {
    let level = service_from_stack(state)?.and_then(|service| service.required_level);
    push_optional_number(state, level.map(f64::from));
    Ok(1)
}

fn get_trainer_service_skill_req(state: &mut LuaState) -> LuaResult<u32> {
    let requirement = service_from_stack(state)?.and_then(|service| service.required_skill);
    let Some(requirement) = requirement else {
        state.push(Val::Nil);
        state.push(Val::Nil);
        state.push(Val::Nil);
        return Ok(3);
    };
    let skill_name = create_string(state, &requirement.name);
    state.push(skill_name);
    state.push(Val::Num(requirement.rank as f64));
    state.push(Val::Bool(requirement.met));
    Ok(3)
}

fn get_trainer_service_skill_line(state: &mut LuaState) -> LuaResult<u32> {
    let requirement = service_from_stack(state)?.and_then(|service| service.required_skill);
    match requirement {
        Some(requirement) => {
            let skill_name = create_string(state, &requirement.name);
            state.push(skill_name);
        }
        None => state.push(Val::Nil),
    }
    Ok(1)
}

fn get_trainer_service_num_ability_req(state: &mut LuaState) -> LuaResult<u32> {
    let count = service_from_stack(state)?.map_or(0, |service| service.ability_requirements.len());
    state.push(Val::Num(count as f64));
    Ok(1)
}

fn get_trainer_service_ability_req(state: &mut LuaState) -> LuaResult<u32> {
    let service_index = i32::from_stack(state, 1)?;
    let requirement_index = i32::from_stack(state, 2)?
        .checked_sub(1)
        .and_then(|index| usize::try_from(index).ok());
    let requirement = service_from_index(state, service_index)?.and_then(|service| {
        requirement_index.and_then(|index| service.ability_requirements.get(index).cloned())
    });
    match requirement {
        Some(requirement) => {
            let name = create_string(state, &requirement.name);
            state.push(name);
            state.push(Val::Bool(requirement.met));
        }
        None => {
            state.push(Val::Nil);
            state.push(Val::Bool(false));
        }
    }
    Ok(2)
}

fn get_trainer_service_type_filter(state: &mut LuaState) -> LuaResult<u32> {
    let filter = String::from_stack(state, 1)?;
    let visible = match filter.as_str() {
        "available" => borrow_state(state)?.trainer.show_available,
        "unavailable" => borrow_state(state)?.trainer.show_unavailable,
        "used" => borrow_state(state)?.trainer.show_used,
        _ => false,
    };
    state.push(Val::Bool(visible));
    Ok(1)
}

fn set_trainer_service_type_filter(state: &mut LuaState) -> LuaResult<u32> {
    let filter = String::from_stack(state, 1)?;
    let visible = bool::from_stack(state, 2)?;
    let mut sim = borrow_state_mut(state)?;
    match filter.as_str() {
        "available" => sim.trainer.show_available = visible,
        "unavailable" => sim.trainer.show_unavailable = visible,
        "used" => sim.trainer.show_used = visible,
        _ => {}
    }
    Ok(0)
}

fn select_trainer_service(state: &mut LuaState) -> LuaResult<u32> {
    let service_index = i32::from_stack(state, 1)?;
    let mut sim = borrow_state_mut(state)?;
    sim.trainer.selected_service_index = if sim.trainer.service_at(service_index).is_some() {
        Some(service_index)
    } else {
        None
    };
    Ok(0)
}

fn get_trainer_selection_index(state: &mut LuaState) -> LuaResult<u32> {
    let selected = borrow_state(state)?
        .trainer
        .selected_service_index
        .unwrap_or(0);
    state.push(Val::Num(selected as f64));
    Ok(1)
}

fn get_trainer_service_step_index(state: &mut LuaState) -> LuaResult<u32> {
    let index = borrow_state(state)?.trainer.step_service_index;
    push_optional_number(state, index.map(f64::from));
    Ok(1)
}

fn get_trainer_tradeskill_rank_values(state: &mut LuaState) -> LuaResult<u32> {
    let values = borrow_state(state)?.trainer.tradeskill_rank;
    push_rank_values(state, values);
    Ok(3)
}

fn push_rank_values(state: &mut LuaState, values: Option<(u32, u32, u32)>) {
    let values =
        values.map(|(rank, maximum, modifier)| [rank as f64, maximum as f64, modifier as f64]);
    for value in values.map_or([None; 3], |values| values.map(Some)) {
        push_optional_number(state, value);
    }
}

fn is_tradeskill_trainer(state: &mut LuaState) -> LuaResult<u32> {
    let is_tradeskill = borrow_state(state)?.trainer.trainer_type
        == crate::c_api::trainer_service::TrainerType::Tradeskills;
    state.push(Val::Bool(is_tradeskill));
    Ok(1)
}

fn buy_trainer_service(state: &mut LuaState) -> LuaResult<u32> {
    let service_index = i32::from_stack(state, 1)?;
    let changed = {
        let mut sim = borrow_state_mut(state)?;
        mark_service_used(&mut sim, service_index)
    };
    if changed {
        fire_named_event_state(state, "TRAINER_UPDATE", &[]);
    }
    Ok(0)
}

fn mark_service_used(sim: &mut crate::lua_api::state::SimState, service_index: i32) -> bool {
    let Some(spell_id) = sim
        .trainer
        .service_at(service_index)
        .filter(|service| service.service_type == TrainerServiceType::Available)
        .map(|service| service.spell_id)
    else {
        return false;
    };
    let Some(stored) = sim
        .trainer
        .services
        .iter_mut()
        .find(|stored| stored.spell_id == spell_id)
    else {
        return false;
    };
    stored.service_type = TrainerServiceType::Used;
    true
}

fn close_trainer(state: &mut LuaState) -> LuaResult<u32> {
    fire_named_event_state(state, "TRAINER_CLOSED", &[]);
    Ok(0)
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

fn service_from_stack(state: &mut LuaState) -> LuaResult<Option<TrainerService>> {
    let index = i32::from_stack(state, 1)?;
    service_from_index(state, index)
}

fn service_from_index(state: &LuaState, index: i32) -> LuaResult<Option<TrainerService>> {
    Ok(borrow_state(state)?.trainer.service_at(index).cloned())
}

fn push_optional_number(state: &mut LuaState, number: Option<f64>) {
    state.push(number.map_or(Val::Nil, Val::Num));
}
