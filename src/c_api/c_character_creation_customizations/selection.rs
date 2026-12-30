//! The selected choices of a character: random at first, then kept for each race and sex.

use super::catalog::{OptionRow, options_of};
use super::rules::{Character, Rules, Selection};
use super::validation::revalidate;
use crate::lua_api::globals::real::math_extensions::random_index;
use crate::lua_api::methods::{borrow_state, borrow_state_mut};
use rilua::{LuaResult, vm::state::LuaState};

const NEVER_RANDOM: u32 = 8;
const NOT_RANDOMIZED: u32 = 4;

pub(super) fn stored(state: &mut LuaState, character: Character) -> LuaResult<Selection> {
    let key = (character.race, character.sex);
    let known = borrow_state(state)?
        .customization_selections
        .get(&key)
        .cloned();
    let selection = settle(state, character, known.unwrap_or_default())?;
    store(state, character, selection.clone())?;
    Ok(selection)
}

pub(super) fn store(
    state: &mut LuaState,
    character: Character,
    selection: Selection,
) -> LuaResult<()> {
    let key = (character.race, character.sex);
    let mut sim = borrow_state_mut(state)?;
    sim.customization_selections.insert(key, selection);
    Ok(())
}

/// Rolls each available option among its valid choices. An option without one is skipped.
pub(super) fn randomize(
    state: &mut LuaState,
    character: Character,
    start: &Selection,
) -> LuaResult<Selection> {
    let mut selection = start.clone();
    borrow_state_mut(state)?
        .customization_memory
        .forget_checkboxes();
    for option in options_of(character) {
        if option.flags & NOT_RANDOMIZED != 0 {
            continue;
        }
        let candidates = {
            let sim = borrow_state(state)?;
            let rules = Rules {
                sim: &sim,
                character,
                selection: &selection,
            };
            random_choices(&rules, option)
        };
        if let Some(index) = random_index(state, candidates.len())? {
            selection.insert(option.id, candidates[index]);
        }
    }
    revalidate(state, character, start, selection, None)
}

/// Replaces each missing or invalid choice by a random valid one. A new choice can make the
/// choice of a dependent option invalid, so this repeats until nothing changes.
pub(super) fn settle(
    state: &mut LuaState,
    character: Character,
    mut selection: Selection,
) -> LuaResult<Selection> {
    let options = options_of(character);
    for _ in options {
        let before = selection.clone();
        for option in options {
            settle_option(state, character, &mut selection, option)?;
        }
        if selection == before {
            break;
        }
    }
    Ok(selection)
}

fn settle_option(
    state: &mut LuaState,
    character: Character,
    selection: &mut Selection,
    option: &OptionRow,
) -> LuaResult<()> {
    let candidates = {
        let sim = borrow_state(state)?;
        let rules = Rules {
            sim: &sim,
            character,
            selection,
        };
        replacements(&rules, option)
    };
    let Some(candidates) = candidates else {
        return Ok(());
    };
    match random_index(state, candidates.len())? {
        Some(index) => selection.insert(option.id, candidates[index]),
        None => selection.remove(&option.id),
    };
    Ok(())
}

/// `None` keeps the current choice.
fn replacements(rules: &Rules, option: &OptionRow) -> Option<Vec<u32>> {
    let current = rules.selection.get(&option.id);
    let keeps_current = rules
        .valid_choices(option)
        .any(|row| Some(&row.id) == current);
    (!keeps_current).then(|| random_choices(rules, option))
}

pub(super) fn random_choices(rules: &Rules, option: &OptionRow) -> Vec<u32> {
    let choices = rules.valid_choices(option);
    let random = choices.filter(|row| row.flags & NEVER_RANDOM == 0);
    random.map(|row| row.id).collect()
}
