//! `ClassTrainerFrame` globals of Vanilla, TBC and Wrath for a profession
//! trainer, and `A_Admin.OpenTrainer`, which stands for talking to the NPC.
//! Class and pet trainers are not modeled.

use super::classic_profession_values::{
    self as values, Global, int_arg, push_checked, push_number, push_optional, push_text,
};
use crate::c_api::classic_professions::catalog::{self, Recipe};
use crate::c_api::classic_professions::list::{List, Row};
use crate::c_api::classic_professions::trainer::{self, Filters};
use crate::c_api::classic_professions::{BLACKSMITHING, ENCHANTING};
use crate::lua_api::globals::enum_data::PLAYER_INTERACTION_TYPE;
use crate::lua_api::methods::{borrow_state, borrow_state_mut, val_to_string};
use crate::lua_api::script_helpers::fire_named_event_state;
use crate::lua_api::state::SimState;
use crate::lua_bridge::{TableBuilder, stack_val, table_set_rust_fn_static};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val, runtime_error};

const GLOBALS: &[Global] = &[
    ("GetNumTrainerServices", get_num_services),
    ("GetTrainerServiceInfo", get_service_info),
    ("GetTrainerSelectionIndex", get_selection_index),
    ("SelectTrainerService", select_service),
    ("BuyTrainerService", buy_service),
    ("CloseTrainer", close_trainer),
    ("CollapseTrainerSkillLine", collapse_header),
    ("ExpandTrainerSkillLine", expand_header),
    ("GetTrainerServiceIcon", get_icon),
    ("GetTrainerServiceCost", get_cost),
    ("GetTrainerServiceDescription", get_description),
    ("GetTrainerServiceItemLink", get_item_link),
    ("GetTrainerServiceLevelReq", get_level_requirement),
    ("GetTrainerServiceSkillReq", get_skill_requirement),
    ("GetTrainerServiceSkillLine", get_skill_line),
    (
        "GetTrainerServiceNumAbilityReq",
        get_num_ability_requirements,
    ),
    ("GetTrainerServiceAbilityReq", get_ability_requirement),
    ("IsTradeskillTrainer", is_tradeskill_trainer),
    ("IsTrainerServiceLearnSpell", is_learn_spell),
    ("GetTrainerGreetingText", get_greeting),
    ("GetNumPrimaryProfessions", get_num_primary_professions),
];

/// Only the 3.3.5 frame reads a step requirement.
#[cfg(feature = "client-wrath")]
const WRATH: &[Global] = &[("GetTrainerServiceStepReq", get_step_requirement)];

/// Wrath keeps its filter globals in `wrath_startup_queries`.
#[cfg(not(feature = "client-wrath"))]
const FILTERS: &[Global] = &[
    ("GetTrainerServiceTypeFilter", get_filter),
    ("SetTrainerServiceTypeFilter", set_filter),
    ("UnitCharacterPoints", unit_character_points),
];

pub(crate) fn register(state: &mut LuaState) -> LuaResult<()> {
    #[cfg(feature = "client-wrath")]
    let groups = [GLOBALS, WRATH];
    #[cfg(not(feature = "client-wrath"))]
    let groups = [GLOBALS, FILTERS];
    for (name, function) in groups.into_iter().flatten() {
        table_set_rust_fn_static(state, state.global, name, *function)?;
    }
    Ok(())
}

pub(crate) fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    builder.set_function("OpenTrainer", open_trainer)
}

fn filters(sim: &SimState) -> Filters {
    #[cfg(feature = "client-wrath")]
    return sim.wrath_trainer_filters;
    #[cfg(not(feature = "client-wrath"))]
    return sim.classic_professions.trainer_filters.0;
}

/// `A_Admin.OpenTrainer([profession])`: `"Blacksmithing"` or `"Enchanting"`.
fn open_trainer(state: &mut LuaState) -> LuaResult<u32> {
    let name = val_to_string(state, stack_val(state, 1));
    let line = match name.as_deref() {
        None => BLACKSMITHING,
        Some(name) => [BLACKSMITHING, ENCHANTING]
            .into_iter()
            .find(|&line| catalog::profession_name(line) == Some(name))
            .ok_or_else(|| runtime_error("A_Admin.OpenTrainer: unknown profession"))?,
    };
    trainer::open(&mut *borrow_state_mut(state)?, line);
    show_interaction(state)?;
    Ok(0)
}

fn interaction_id() -> LuaResult<i32> {
    PLAYER_INTERACTION_TYPE
        .1
        .iter()
        .position(|entry| *entry == "Trainer")
        .map(|position| position as i32)
        .ok_or_else(|| runtime_error("Enum.PlayerInteractionType.Trainer is not defined"))
}

/// Wrath UIParent opens on `TRAINER_SHOW`, later clients through the
/// player-interaction manager.
fn show_interaction(state: &mut LuaState) -> LuaResult<()> {
    if cfg!(feature = "client-wrath") {
        fire_named_event_state(state, "TRAINER_SHOW", &[]);
        return Ok(());
    }
    let interaction = interaction_id()?;
    borrow_state_mut(state)?
        .active_player_interactions
        .insert(interaction);
    let argument = [Val::Num(f64::from(interaction))];
    fire_named_event_state(state, "PLAYER_INTERACTION_MANAGER_FRAME_SHOW", &argument);
    Ok(())
}

fn close_trainer(state: &mut LuaState) -> LuaResult<u32> {
    let interaction = interaction_id()?;
    borrow_state_mut(state)?
        .active_player_interactions
        .remove(&interaction);
    fire_named_event_state(state, "TRAINER_CLOSED", &[]);
    Ok(0)
}

/// Rows of the open trainer; `None` before a trainer was opened.
fn current_list(state: &LuaState) -> LuaResult<Option<List>> {
    let sim = borrow_state(state)?;
    Ok(sim
        .classic_professions
        .trainer
        .line
        .map(|line| trainer::services_list(&sim, line, filters(&sim))))
}

pub(crate) fn recipe_at(state: &LuaState, index: i32) -> LuaResult<Option<&'static Recipe>> {
    Ok(current_list(state)?.and_then(|list| list.recipe(index)))
}

fn recipe_argument(state: &LuaState) -> LuaResult<Option<&'static Recipe>> {
    recipe_at(state, int_arg(state, 1))
}

fn get_num_services(state: &mut LuaState) -> LuaResult<u32> {
    let shown = current_list(state)?.map_or(0, |list| list.shown);
    push_number(state, shown as u32);
    Ok(1)
}

/// `name, subText, type, isExpanded`.
fn get_service_info(state: &mut LuaState) -> LuaResult<u32> {
    let index = int_arg(state, 1);
    let list = current_list(state)?;
    match list.as_ref().and_then(|list| list.row(index)) {
        Some(Row::Header { name, expanded }) => {
            push_text(state, name);
            push_text(state, "");
            push_text(state, "header");
            push_checked(state, *expanded);
        }
        Some(Row::Recipe(recipe)) => {
            let service_type = trainer::service_type(&*borrow_state(state)?, recipe);
            push_text(state, recipe.name);
            push_text(state, "");
            push_text(state, service_type);
            state.push(Val::Nil);
        }
        None => return Ok(0),
    }
    Ok(4)
}

fn get_selection_index(state: &mut LuaState) -> LuaResult<u32> {
    let selected = borrow_state(state)?.classic_professions.trainer.selected;
    let index = current_list(state)?.map_or(0, |list| list.index_of(selected));
    push_number(state, index as u32);
    Ok(1)
}

fn select_service(state: &mut LuaState) -> LuaResult<u32> {
    let selected = recipe_argument(state)?.map(|recipe| recipe.spell);
    borrow_state_mut(state)?
        .classic_professions
        .trainer
        .selected = selected;
    Ok(0)
}

fn buy_service(state: &mut LuaState) -> LuaResult<u32> {
    let Some(recipe) = recipe_argument(state)? else {
        return Ok(0);
    };
    if !trainer::learn(&mut *borrow_state_mut(state)?, recipe) {
        return Ok(0);
    }
    fire_named_event_state(state, "PLAYER_MONEY", &[]);
    fire_named_event_state(state, "TRAINER_UPDATE", &[]);
    let (trade, craft) = {
        let sim = borrow_state(state)?;
        let professions = &sim.classic_professions;
        (
            professions.trade_line == Some(recipe.skill_line),
            professions.craft_line == Some(recipe.skill_line),
        )
    };
    if trade {
        fire_named_event_state(state, "TRADE_SKILL_UPDATE", &[]);
    }
    if craft {
        fire_named_event_state(state, "CRAFT_UPDATE", &[]);
    }
    Ok(0)
}

fn collapse_header(state: &mut LuaState) -> LuaResult<u32> {
    set_collapsed(state, true)
}

fn expand_header(state: &mut LuaState) -> LuaResult<u32> {
    set_collapsed(state, false)
}

/// Index zero means every header. `TRAINER_UPDATE` follows only a change: the
/// frame expands all headers while it handles the event.
fn set_collapsed(state: &mut LuaState, collapsed: bool) -> LuaResult<u32> {
    let index = int_arg(state, 1);
    let Some(list) = current_list(state)? else {
        return Ok(0);
    };
    let names = list.header_names(index);
    let changed = {
        let mut sim = borrow_state_mut(state)?;
        let window = &mut sim.classic_professions.trainer;
        names.into_iter().fold(false, |changed, name| {
            let one = if collapsed {
                window.collapsed.insert(name)
            } else {
                window.collapsed.remove(&name)
            };
            changed || one
        })
    };
    if changed {
        fire_named_event_state(state, "TRAINER_UPDATE", &[]);
    }
    Ok(0)
}

fn get_icon(state: &mut LuaState) -> LuaResult<u32> {
    match recipe_argument(state)? {
        Some(recipe) => push_number(state, values::recipe_icon(recipe)),
        None => state.push(Val::Nil),
    }
    Ok(1)
}

/// No service teaches a new profession: `moneyCost, isProfession`, or on
/// Wrath `moneyCost, talentPointCost, professionPointCost`.
fn get_cost(state: &mut LuaState) -> LuaResult<u32> {
    let cost = recipe_argument(state)?.map_or(0, trainer::cost);
    push_number(state, cost);
    if cfg!(feature = "client-wrath") {
        push_number(state, 0);
        push_number(state, 0);
        return Ok(3);
    }
    state.push(Val::Bool(false));
    Ok(2)
}

/// `stepName, hasRequirement`: recipes have no step.
#[cfg(feature = "client-wrath")]
fn get_step_requirement(_state: &mut LuaState) -> LuaResult<u32> {
    Ok(0)
}

fn get_description(state: &mut LuaState) -> LuaResult<u32> {
    let description = recipe_argument(state)?.map_or("", |recipe| recipe.description);
    push_text(state, description);
    Ok(1)
}

fn get_item_link(state: &mut LuaState) -> LuaResult<u32> {
    let link = match recipe_argument(state)? {
        Some(recipe) if recipe.item == 0 => Some(values::recipe_link(recipe)),
        Some(recipe) => values::item_link(state, recipe.item)?,
        None => None,
    };
    push_optional(state, link)
}

/// Profession recipes have no level requirement.
fn get_level_requirement(state: &mut LuaState) -> LuaResult<u32> {
    push_number(state, 0);
    Ok(1)
}

/// `skillName, rank, hasRequirement`.
fn get_skill_requirement(state: &mut LuaState) -> LuaResult<u32> {
    let Some(recipe) = recipe_argument(state)? else {
        return Ok(0);
    };
    let rank = borrow_state(state)?
        .classic_professions
        .rank(recipe.skill_line);
    let required = trainer::required_rank(recipe);
    push_text(
        state,
        catalog::profession_name(recipe.skill_line).unwrap_or_default(),
    );
    push_number(state, required);
    push_checked(state, rank >= required);
    Ok(3)
}

fn get_skill_line(state: &mut LuaState) -> LuaResult<u32> {
    let name = recipe_argument(state)?
        .and_then(|recipe| catalog::profession_name(recipe.skill_line))
        .map(str::to_string);
    push_optional(state, name)
}

fn get_num_ability_requirements(state: &mut LuaState) -> LuaResult<u32> {
    push_number(state, 0);
    Ok(1)
}

fn get_ability_requirement(_state: &mut LuaState) -> LuaResult<u32> {
    Ok(0)
}

fn is_tradeskill_trainer(state: &mut LuaState) -> LuaResult<u32> {
    let open = borrow_state(state)?
        .classic_professions
        .trainer
        .line
        .is_some();
    push_checked(state, open);
    Ok(1)
}

/// A recipe service teaches no player or pet spell.
fn is_learn_spell(state: &mut LuaState) -> LuaResult<u32> {
    state.push(Val::Nil);
    state.push(Val::Nil);
    Ok(2)
}

/// The greeting is server text.
fn get_greeting(state: &mut LuaState) -> LuaResult<u32> {
    push_text(state, "");
    Ok(1)
}

fn get_num_primary_professions(state: &mut LuaState) -> LuaResult<u32> {
    push_number(state, 2);
    Ok(1)
}

#[cfg(not(feature = "client-wrath"))]
fn filter_index(state: &LuaState) -> LuaResult<usize> {
    let name = val_to_string(state, stack_val(state, 1));
    ["available", "unavailable", "used"]
        .iter()
        .position(|filter| Some(*filter) == name.as_deref())
        .ok_or_else(|| runtime_error("unknown trainer service filter category"))
}

#[cfg(not(feature = "client-wrath"))]
fn get_filter(state: &mut LuaState) -> LuaResult<u32> {
    let index = filter_index(state)?;
    let shown = filters(&*borrow_state(state)?)[index];
    state.push(Val::Bool(shown));
    Ok(1)
}

#[cfg(not(feature = "client-wrath"))]
fn set_filter(state: &mut LuaState) -> LuaResult<u32> {
    let index = filter_index(state)?;
    let shown = values::flag_arg(state, 2);
    if filters(&*borrow_state(state)?)[index] != shown {
        borrow_state_mut(state)?
            .classic_professions
            .trainer_filters
            .0[index] = shown;
        fire_named_event_state(state, "TRAINER_UPDATE", &[]);
    }
    Ok(0)
}

#[cfg(not(feature = "client-wrath"))]
fn unit_character_points(state: &mut LuaState) -> LuaResult<u32> {
    push_number(state, 0);
    push_number(state, 0);
    Ok(2)
}
