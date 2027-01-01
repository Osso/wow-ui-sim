//! How one new choice changes the other selected options (clean-room answer 356).

use super::catalog::{self, OptionRow, options_of};
use super::rules::{Character, Rules, Selection};
use super::selection::{random_choices, settle};
use crate::lua_api::SimState;
use crate::lua_api::globals::real::math_extensions::random_index;
use crate::lua_api::methods::{borrow_state, borrow_state_mut};
use rilua::{LuaResult, vm::state::LuaState};

enum Replacement {
    Choice(u32),
    Random(Vec<u32>),
}

/// Writes the choice and validates the rest. An unknown option or choice is not written. A
/// choice that is not valid is written and then replaced; the old one does not come back.
pub(super) fn apply_choice(
    state: &mut LuaState,
    character: Character,
    start: &Selection,
    target: (u32, u32),
) -> LuaResult<Selection> {
    let mut selection = start.clone();
    let known = catalog::find(character, target).is_some();
    if known {
        select_required_choices(state, character, &mut selection, target)?;
        selection.insert(target.0, target.1);
    }
    let written = known.then_some(target.0);
    revalidate(state, character, start, selection, written)
}

fn select_required_choices(
    state: &mut LuaState,
    character: Character,
    selection: &mut Selection,
    target: (u32, u32),
) -> LuaResult<()> {
    let blocking = {
        let sim = borrow_state(state)?;
        let rules = Rules {
            sim: &sim,
            character,
            selection,
        };
        catalog::find(character, target)
            .map(|(option, choice)| rules.blocking_options(option, choice))
    };
    for (option, choices) in blocking.unwrap_or_default() {
        if let Some(index) = random_index(state, choices.len())? {
            selection.insert(option, choices[index]);
        }
    }
    Ok(())
}

/// One pass over the selected options in ID order. Each test uses the changes of the tests
/// before it. `start` is the selection before the change.
pub(super) fn revalidate(
    state: &mut LuaState,
    character: Character,
    start: &Selection,
    mut selection: Selection,
    written: Option<u32>,
) -> LuaResult<Selection> {
    let mut options: Vec<_> = options_of(character).iter().collect();
    options.retain(|option| Some(option.id) != written && selection.contains_key(&option.id));
    options.sort_by_key(|option| option.id);
    for option in options {
        let found = replacement(
            &*borrow_state(state)?,
            character,
            (start, &selection),
            option,
        );
        let choice = match found {
            Replacement::Choice(choice) => Some(choice),
            Replacement::Random(choices) => roll(state, option, &choices)?,
        };
        if let Some(choice) = choice {
            selection.insert(option.id, choice);
        }
    }
    settle(state, character, selection)
}

/// `selections` are the one before the change and the present one.
fn replacement(
    sim: &SimState,
    character: Character,
    selections: (&Selection, &Selection),
    option: &OptionRow,
) -> Replacement {
    let [before, now] = [selections.0, selections.1].map(|selection| Rules {
        sim,
        character,
        selection,
    });
    let memory = &sim.customization_memory;
    let valid: Vec<u32> = now.valid_choices(option).map(|row| row.id).collect();
    let current = now.selection.get(&option.id).copied();
    let mut known = current.into_iter().chain(memory.remembered(option.id));
    let choice = checkbox_choice(&now, option, &valid)
        .or_else(|| known.find(|choice| valid.contains(choice)))
        .or_else(|| same_position(&before, option, current?, &valid));
    choice.map_or_else(
        || Replacement::Random(random_choices(&now, option)),
        Replacement::Choice,
    )
}

/// Unchecked is the first choice; checked is the next valid choice after it.
fn checkbox_choice(rules: &Rules, option: &OptionRow, valid: &[u32]) -> Option<u32> {
    let checked = rules.sim.customization_memory.is_checked(option.id)?;
    let first = option.choices.first()?.id;
    if checked {
        valid.iter().copied().find(|choice| *choice != first)
    } else {
        Some(first)
    }
}

fn same_position(before: &Rules, option: &OptionRow, current: u32, valid: &[u32]) -> Option<u32> {
    let old: Vec<u32> = before.valid_choices(option).map(|row| row.id).collect();
    let position = old.iter().position(|choice| *choice == current)?;
    (old.len() == valid.len()).then(|| valid[position])
}

fn roll(state: &mut LuaState, option: &OptionRow, choices: &[u32]) -> LuaResult<Option<u32>> {
    let index = random_index(state, choices.len())?;
    let choice = index.map(|index| choices[index]);
    if let Some(choice) = choice {
        let mut sim = borrow_state_mut(state)?;
        sim.customization_memory.remember_recent(option.id, choice);
    }
    Ok(choice)
}
