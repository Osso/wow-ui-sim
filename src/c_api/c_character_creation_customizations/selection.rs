//! The selected choices of a character: random at first, then kept for each race and sex.

use super::catalog::{OptionRow, options_of};
use super::rules::{Character, Rules, Selection};
use crate::lua_api::globals::real::math_extensions::random_index;
use crate::lua_api::methods::{borrow_state, borrow_state_mut};
use rilua::{LuaResult, vm::state::LuaState};

const NEVER_RANDOM: u32 = 8;

pub(super) fn stored(state: &mut LuaState, character: Character) -> LuaResult<Selection> {
    let key = (character.race, character.sex);
    let known = borrow_state(state)?
        .customization_selections
        .get(&key)
        .cloned();
    let selection = settle(state, character, known.unwrap_or_default())?;
    borrow_state_mut(state)?
        .customization_selections
        .insert(key, selection.clone());
    Ok(selection)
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
    if !rules.shows_option(option) {
        return Some(Vec::new());
    }
    let current = rules.selection.get(&option.id);
    let valid = option.choices.iter().filter(|row| rules.passes(row.req));
    if valid.clone().any(|row| Some(&row.id) == current) {
        return None;
    }
    let random = valid.filter(|row| row.flags & NEVER_RANDOM == 0);
    Some(random.map(|row| row.id).collect())
}
