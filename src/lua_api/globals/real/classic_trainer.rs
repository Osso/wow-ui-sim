//! `ClassTrainerFrame` globals of Vanilla, TBC and Wrath for class and
//! profession trainers, and `A_Admin.OpenTrainer`, which stands for talking to
//! the NPC. Pet, riding and weapon trainers are not modeled.

use super::classic_profession_values::{
    self as values, Global, int_arg, push_checked, push_number, push_optional, push_text,
};
use crate::c_api::classic_class_trainer::{self as class_trainer, ClassSpell};
use crate::c_api::classic_professions::catalog::{self, Recipe};
use crate::c_api::classic_professions::list::{List, Row};
use crate::c_api::classic_professions::trainer::{self, Filters, Teaches};
use crate::c_api::classic_professions::{self, BLACKSMITHING, ENCHANTING};
#[cfg(not(feature = "client-mists"))]
use crate::c_api::classic_talents;
#[cfg(feature = "client-mists")]
use crate::c_api::mists_talents::unspent_talents;
use crate::c_api::trainer_service;
use crate::lua_api::globals::admin::{change_and_compare_bars, publish_learned_spell};
use crate::lua_api::globals::enum_data::PLAYER_INTERACTION_TYPE;
use crate::lua_api::globals::missing_surface::professions::primary_profession_skill_lines;
use crate::lua_api::globals::real::texture_result::push_texture;
use crate::lua_api::globals::unit_api::canonical_unit;
use crate::lua_api::globals::unit_misc::read_existing_unit;
use crate::lua_api::methods::{borrow_state, borrow_state_mut, val_to_string};
use crate::lua_api::script_helpers::fire_named_event_state;
use crate::lua_api::state::SimState;
#[cfg(feature = "client-wrath")]
use crate::lua_bridge::FromStack;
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
    ("GetTrainerGreetingText", trainer_service::get_greeting),
    ("GetNumPrimaryProfessions", get_num_primary_professions),
    ("UnitCharacterPoints", unit_character_points),
];

/// Only the 3.3.5 frame reads a step requirement.
#[cfg(feature = "client-wrath")]
const WRATH: &[Global] = &[("GetTrainerServiceStepReq", get_step_requirement)];

/// Wrath keeps its filter globals in `wrath_startup_queries`.
#[cfg(not(feature = "client-wrath"))]
const FILTERS: &[Global] = &[
    ("GetTrainerServiceTypeFilter", get_filter),
    ("SetTrainerServiceTypeFilter", set_filter),
];

pub(crate) fn register(state: &mut LuaState) -> LuaResult<()> {
    #[cfg(feature = "client-wrath")]
    let groups = [GLOBALS, WRATH];
    #[cfg(not(feature = "client-wrath"))]
    let groups = [GLOBALS, FILTERS];
    for (name, function) in groups.into_iter().flatten() {
        table_set_rust_fn_static(state, state.global, name, *function)?;
    }
    // It asks the server for a trainer window. INFERRED: without a trainer no answer comes.
    #[cfg(feature = "client-mists")]
    table_set_rust_fn_static(
        state,
        state.global,
        "OpenTrainer",
        crate::c_api::helpers::checked::<()>,
    )?;
    Ok(())
}

pub(crate) fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    #[cfg(feature = "client-wrath")]
    let builder = builder.set_function("SetTrainerStep", set_step)?;
    builder.set_function("OpenTrainer", open_trainer)
}

fn filters(sim: &SimState) -> Filters {
    #[cfg(feature = "client-wrath")]
    return sim.wrath_trainer_filters;
    #[cfg(not(feature = "client-wrath"))]
    return sim.classic_professions.trainer_filters.0;
}

/// `A_Admin.OpenTrainer([name])`: `"Class"`, `"Blacksmithing"` or
/// `"Enchanting"`.
fn open_trainer(state: &mut LuaState) -> LuaResult<u32> {
    let name = val_to_string(state, stack_val(state, 1));
    let teaches = match name.as_deref() {
        None => Teaches::Profession(BLACKSMITHING),
        Some("Class") => Teaches::Class,
        Some(name) => Teaches::Profession(profession_named(name)?),
    };
    let selected = {
        let sim = borrow_state(state)?;
        match teaches {
            Teaches::Class => class_trainer::first_available(&sim),
            Teaches::Profession(line) => trainer::first_available(&sim, line),
        }
    };
    trainer::open(&mut *borrow_state_mut(state)?, teaches, selected);
    show_interaction(state)?;
    Ok(0)
}

fn profession_named(name: &str) -> LuaResult<u32> {
    [BLACKSMITHING, ENCHANTING]
        .into_iter()
        .find(|&line| catalog::profession_name(line) == Some(name))
        .ok_or_else(|| runtime_error("A_Admin.OpenTrainer: unknown trainer"))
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
    let interaction = interaction_id()?;
    borrow_state_mut(state)?.open_interaction(interaction);
    if cfg!(feature = "client-wrath") {
        fire_named_event_state(state, "TRAINER_SHOW", &[]);
        return Ok(());
    }
    let argument = [Val::Num(f64::from(interaction))];
    fire_named_event_state(state, "PLAYER_INTERACTION_MANAGER_FRAME_SHOW", &argument);
    Ok(())
}

fn close_trainer(state: &mut LuaState) -> LuaResult<u32> {
    let interaction = interaction_id()?;
    borrow_state_mut(state)?.end_interaction(interaction);
    fire_named_event_state(state, "TRAINER_CLOSED", &[]);
    Ok(0)
}

/// One row of the open trainer.
#[derive(Clone, Copy)]
pub(crate) enum Service {
    Recipe(&'static Recipe),
    Spell(&'static ClassSpell),
}

impl Service {
    pub(crate) fn spell(self) -> u32 {
        match self {
            Self::Recipe(recipe) => recipe.spell,
            Self::Spell(entry) => entry.spell,
        }
    }

    fn name(self) -> &'static str {
        match self {
            Self::Recipe(recipe) => recipe.name,
            Self::Spell(entry) => entry.name,
        }
    }

    fn sub_text(self) -> &'static str {
        match self {
            Self::Recipe(_) => "",
            Self::Spell(entry) => entry.rank,
        }
    }

    pub(crate) fn description(self, sim: &SimState) -> String {
        match self {
            Self::Recipe(recipe) => recipe.description.to_owned(),
            Self::Spell(entry) => class_trainer::description(sim, entry),
        }
    }

    fn service_type(self, sim: &SimState) -> &'static str {
        match self {
            Self::Recipe(recipe) => trainer::service_type(sim, recipe),
            Self::Spell(entry) => class_trainer::service_type(sim, entry),
        }
    }

    fn cost(self) -> u32 {
        match self {
            Self::Recipe(recipe) => trainer::cost(recipe),
            Self::Spell(entry) => class_trainer::cost(entry),
        }
    }

    pub(crate) fn title(self) -> (&'static str, &'static str) {
        (self.name(), self.sub_text())
    }
}

/// Rows of the open trainer; `None` before a trainer was opened.
fn current_list(state: &LuaState) -> LuaResult<Option<List<Service>>> {
    let sim = borrow_state(state)?;
    let shown = filters(&sim);
    Ok(sim
        .classic_professions
        .trainer
        .teaches
        .map(|teaches| match teaches {
            Teaches::Profession(line) => {
                trainer::services_list(&sim, line, shown).map(Service::Recipe)
            }
            Teaches::Class => class_trainer::services_list(&sim, shown).map(Service::Spell),
        }))
}

pub(crate) fn service_at(state: &LuaState, index: i32) -> LuaResult<Option<Service>> {
    Ok(current_list(state)?.and_then(|list| list.recipe(index)))
}

fn service_argument(state: &LuaState) -> LuaResult<Option<Service>> {
    service_at(state, int_arg(state, 1))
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
        Some(Row::Recipe(service)) => {
            let service_type = service.service_type(&*borrow_state(state)?);
            push_text(state, service.name());
            push_text(state, service.sub_text());
            push_text(state, service_type);
            state.push(Val::Nil);
        }
        None => return Ok(0),
    }
    Ok(4)
}

fn get_selection_index(state: &mut LuaState) -> LuaResult<u32> {
    let selected = borrow_state(state)?.classic_professions.trainer.selected;
    let index = current_list(state)?.map_or(0, |list| {
        list.position_of(|service| Some(service.spell()) == selected)
    });
    push_number(state, index as u32);
    Ok(1)
}

fn select_service(state: &mut LuaState) -> LuaResult<u32> {
    let selected = service_argument(state)?.map(Service::spell);
    borrow_state_mut(state)?
        .classic_professions
        .trainer
        .selected = selected;
    Ok(0)
}

fn buy_service(state: &mut LuaState) -> LuaResult<u32> {
    match service_argument(state)? {
        Some(Service::Recipe(recipe)) => buy_recipe(state, recipe)?,
        Some(Service::Spell(entry)) => buy_spell(state, entry)?,
        None => {}
    }
    Ok(0)
}

fn buy_recipe(state: &mut LuaState, recipe: &Recipe) -> LuaResult<()> {
    if !trainer::learn(&mut *borrow_state_mut(state)?, recipe) {
        return Ok(());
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
    Ok(())
}

/// INFERRED event order: the money, the learned spell as for `A_Admin.LearnSpell`, then
/// the trainer.
fn buy_spell(state: &mut LuaState, entry: &ClassSpell) -> LuaResult<()> {
    let (placed, bars) = change_and_compare_bars(state, |sim| class_trainer::learn(sim, entry))?;
    let Some(placed) = placed else {
        return Ok(());
    };
    fire_named_event_state(state, "PLAYER_MONEY", &[]);
    publish_learned_spell(state, entry.spell, &bars, &placed)?;
    fire_named_event_state(state, "TRAINER_UPDATE", &[]);
    Ok(())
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
    match service_argument(state)? {
        Some(Service::Recipe(recipe)) => push_texture(state, values::recipe_icon(recipe)),
        Some(Service::Spell(entry)) => push_texture(state, entry.icon),
        None => state.push(Val::Nil),
    }
    Ok(1)
}

/// No service teaches a new profession: `moneyCost, isProfession`, or on
/// Wrath `moneyCost, talentPointCost, professionPointCost`.
fn get_cost(state: &mut LuaState) -> LuaResult<u32> {
    let cost = service_argument(state)?.map_or(0, Service::cost);
    push_number(state, cost);
    if cfg!(feature = "client-wrath") {
        push_number(state, 0);
        push_number(state, 0);
        return Ok(3);
    }
    state.push(Val::Bool(false));
    Ok(2)
}

/// `stepName, isDone`: nothing without a step.
#[cfg(feature = "client-wrath")]
fn get_step_requirement(state: &mut LuaState) -> LuaResult<u32> {
    let Some((name, is_done)) = borrow_state(state)?.trainer.step.clone() else {
        return Ok(0);
    };
    push_text(state, &name);
    push_checked(state, is_done);
    Ok(2)
}

/// `A_Admin.SetTrainerStep(name, isDone)`; no name removes the step.
#[cfg(feature = "client-wrath")]
fn set_step(state: &mut LuaState) -> LuaResult<u32> {
    let name = Option::<String>::from_stack(state, 1)?;
    let is_done = Option::<bool>::from_stack(state, 2)?.unwrap_or_default();
    borrow_state_mut(state)?.trainer.step = name.map(|name| (name, is_done));
    fire_named_event_state(state, "TRAINER_UPDATE", &[]);
    Ok(0)
}

fn get_description(state: &mut LuaState) -> LuaResult<u32> {
    let description = match service_argument(state)? {
        Some(service) => service.description(&*borrow_state(state)?),
        None => String::new(),
    };
    push_text(state, &description);
    Ok(1)
}

fn get_item_link(state: &mut LuaState) -> LuaResult<u32> {
    let link = match service_argument(state)? {
        Some(Service::Recipe(recipe)) if recipe.item == 0 => Some(values::recipe_link(recipe)),
        Some(Service::Recipe(recipe)) => values::item_link(state, recipe.item)?,
        Some(Service::Spell(entry)) => Some(format!(
            "|cff71d5ff|Hspell:{}|h[{}]|h|r",
            entry.spell, entry.name
        )),
        None => None,
    };
    push_optional(state, link)
}

/// Profession recipes have no level requirement.
fn get_level_requirement(state: &mut LuaState) -> LuaResult<u32> {
    let level = match service_argument(state)? {
        Some(Service::Spell(entry)) => entry.level,
        _ => 0,
    };
    push_number(state, level);
    Ok(1)
}

/// `skillName, rank, hasRequirement`; nothing for a class spell.
fn get_skill_requirement(state: &mut LuaState) -> LuaResult<u32> {
    let Some(Service::Recipe(recipe)) = service_argument(state)? else {
        return Ok(0);
    };
    let rank = classic_professions::rank(&*borrow_state(state)?, recipe.skill_line);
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
    let name = match service_argument(state)? {
        Some(Service::Recipe(recipe)) => catalog::profession_name(recipe.skill_line),
        Some(Service::Spell(entry)) => Some(entry.line),
        None => None,
    };
    push_optional(state, name.map(str::to_string))
}

/// The spell that a class service requires, if the client tables name it.
fn required_spell(state: &LuaState) -> LuaResult<Option<(u32, &'static ClassSpell)>> {
    let Some(Service::Spell(entry)) = service_argument(state)? else {
        return Ok(None);
    };
    Ok(class_trainer::spell(entry.requires).map(|required| (required.spell, required)))
}

fn get_num_ability_requirements(state: &mut LuaState) -> LuaResult<u32> {
    let count = u8::from(required_spell(state)?.is_some());
    push_number(state, count);
    Ok(1)
}

/// `abilityName, hasRequirement`.
fn get_ability_requirement(state: &mut LuaState) -> LuaResult<u32> {
    let Some((spell, required)) = required_spell(state)? else {
        return Ok(0);
    };
    let known = class_trainer::knows(&*borrow_state(state)?, spell);
    push_text(state, &format!("{} ({})", required.name, required.rank));
    push_checked(state, known);
    Ok(2)
}

fn is_tradeskill_trainer(state: &mut LuaState) -> LuaResult<u32> {
    let teaches = borrow_state(state)?.classic_professions.trainer.teaches;
    let open = matches!(teaches, Some(Teaches::Profession(_)));
    push_checked(state, open);
    Ok(1)
}

/// `isLearnSpell, isPetLearnSpell`: each service teaches a spell, and there is no pet trainer.
fn is_learn_spell(state: &mut LuaState) -> LuaResult<u32> {
    let is_service = service_argument(state)?.is_some();
    push_checked(state, is_service);
    state.push(Val::Nil);
    Ok(2)
}

const MAX_PRIMARY_PROFESSIONS: u32 = 2;

fn known_primary_professions(state: &LuaState) -> u32 {
    let known = primary_profession_skill_lines(state);
    known.into_iter().flatten().count() as u32
}

#[cfg(not(feature = "client-mists"))]
fn unspent_talents(sim: &SimState) -> u32 {
    classic_talents::unspent_points(sim, classic_talents::active_group(sim))
}

fn get_num_primary_professions(state: &mut LuaState) -> LuaResult<u32> {
    push_number(state, known_primary_professions(state));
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

/// `talentPoints, professionSlots`: what the player has left. INFERRED: zeros for another unit.
fn unit_character_points(state: &mut LuaState) -> LuaResult<u32> {
    let unit = read_existing_unit(state)?.unwrap_or_default();
    let is_player = canonical_unit(&*borrow_state(state)?, &unit) == "player";
    let (talents, slots) = if is_player {
        let free = MAX_PRIMARY_PROFESSIONS - known_primary_professions(state);
        (unspent_talents(&*borrow_state(state)?), free)
    } else {
        (0, 0)
    };
    push_number(state, talents);
    push_number(state, slots);
    Ok(2)
}
