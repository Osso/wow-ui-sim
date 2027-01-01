//! `ClassTrainerFrame` globals of Vanilla, TBC and Wrath for class and
//! profession trainers, and `A_Admin.OpenTrainer`, which stands for talking to
//! the NPC. Pet, riding and weapon trainers are not modeled.

#[cfg(not(feature = "client-wrath"))]
use super::classic_profession_values as values;
use super::classic_profession_values::Global;
use super::classic_profession_values::push_checked;
use super::classic_profession_values::push_number;
#[cfg(feature = "client-wrath")]
use super::classic_profession_values::push_text;
use crate::c_api::classic_class_trainer::{self as class_trainer, ClassSpell};
use crate::c_api::classic_professions::BLACKSMITHING;
use crate::c_api::classic_professions::ENCHANTING;
use crate::c_api::classic_professions::catalog::{self, Recipe};
use crate::c_api::classic_professions::trainer::{self, Filters, Teaches};
use crate::lua_api::globals::admin::{change_and_compare_bars, publish_learned_spell};
use crate::lua_api::globals::enum_data::PLAYER_INTERACTION_TYPE;
use crate::lua_api::globals::missing_surface::professions::primary_profession_skill_lines;
use crate::lua_api::methods::{borrow_state, borrow_state_mut, val_to_string};
use crate::lua_api::script_helpers::fire_named_event_state;
use crate::lua_api::state::SimState;
#[cfg(feature = "client-wrath")]
use crate::lua_bridge::FromStack;
use crate::lua_bridge::TableBuilder;
use crate::lua_bridge::stack_val;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val, runtime_error};

/// Only the 3.3.5 frame reads a step requirement.
#[cfg(feature = "client-wrath")]
pub const WRATH: &[Global] = &[("GetTrainerServiceStepReq", get_step_requirement)];

/// Wrath keeps its filter globals in `wrath_startup_queries`.
#[cfg(not(feature = "client-wrath"))]
pub const FILTERS: &[Global] = &[
    ("GetTrainerServiceTypeFilter", get_filter),
    ("SetTrainerServiceTypeFilter", set_filter),
];

pub fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    #[cfg(feature = "client-wrath")]
    let builder = builder.set_function("SetTrainerStep", set_step)?;
    builder.set_function("OpenTrainer", open_trainer)
}

pub fn filters(sim: &SimState) -> Filters {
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

pub fn close_trainer(state: &mut LuaState) -> LuaResult<u32> {
    let interaction = interaction_id()?;
    borrow_state_mut(state)?.end_interaction(interaction);
    fire_named_event_state(state, "TRAINER_CLOSED", &[]);
    Ok(0)
}

pub fn buy_recipe(state: &mut LuaState, recipe: &Recipe) -> LuaResult<()> {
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
pub fn buy_spell(state: &mut LuaState, entry: &ClassSpell) -> LuaResult<()> {
    let (placed, bars) = change_and_compare_bars(state, |sim| class_trainer::learn(sim, entry))?;
    let Some(placed) = placed else {
        return Ok(());
    };
    fire_named_event_state(state, "PLAYER_MONEY", &[]);
    publish_learned_spell(state, entry.spell, &bars, &placed)?;
    fire_named_event_state(state, "TRAINER_UPDATE", &[]);
    Ok(())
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

pub fn is_tradeskill_trainer(state: &mut LuaState) -> LuaResult<u32> {
    let teaches = borrow_state(state)?.classic_professions.trainer.teaches;
    let open = matches!(teaches, Some(Teaches::Profession(_)));
    push_checked(state, open);
    Ok(1)
}

pub const MAX_PRIMARY_PROFESSIONS: u32 = 2;

pub fn known_primary_professions(state: &LuaState) -> u32 {
    let known = primary_profession_skill_lines(state);
    known.into_iter().flatten().count() as u32
}

pub fn get_num_primary_professions(state: &mut LuaState) -> LuaResult<u32> {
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
