//! The customization functions of `C_CharacterCreation` (clean-room answer 356). None of them
//! returns a value or fires an event.

use super::rules::Character;
use super::{catalog, creation_character, mark_seen, selection, validation};
use crate::c_api::helpers::read_untainted_signed32_argument;
use crate::lua_api::methods::{borrow_state, borrow_state_mut};
use crate::lua_bridge::stack_val;
use rilua::{LuaResult, RustFn, Val, vm::state::LuaState};

pub(super) const MEMBERS: &[(&str, RustFn)] = &[
    ("SetCustomizationChoice", set_choice),
    ("PreviewCustomizationChoice", preview_choice),
    ("ClearPreviewChoices", clear_preview),
    ("RandomizeCharCustomization", randomize),
    ("MarkCustomizationChoiceAsSeen", mark_choice),
    ("MarkCustomizationOptionAsSeen", mark_option),
    ("SaveSeenChoices", save_seen),
];

fn id_argument(state: &LuaState, index: i32, function: &str, arguments: &str) -> LuaResult<i32> {
    let usage = format!("Usage: C_CharacterCreation.{function}({arguments})");
    read_untainted_signed32_argument(state, index, function, &usage)
}

/// The option and choice IDs. A negative number is an unknown ID.
fn target_arguments(state: &LuaState, function: &str) -> LuaResult<(u32, u32)> {
    let option = id_argument(state, 1, function, "optionID, choiceID")?;
    let choice = id_argument(state, 2, function, "optionID, choiceID")?;
    Ok((option as u32, choice as u32))
}

/// A preview is dropped without a restore, so its changes stay.
fn set_choice(state: &mut LuaState) -> LuaResult<u32> {
    let target = target_arguments(state, "SetCustomizationChoice")?;
    let Some(character) = creation_character(state)? else {
        return Ok(0);
    };
    {
        let memory = &mut borrow_state_mut(state)?.customization_memory;
        memory.preview_start = None;
        if let Some((option, choice)) = catalog::find(character, target) {
            memory.remember_player_choice(option, choice);
        }
    }
    let start = selection::stored(state, character)?;
    let selection = validation::apply_choice(state, character, &start, target)?;
    selection::store(state, character, selection)?;
    Ok(0)
}

fn preview_choice(state: &mut LuaState) -> LuaResult<u32> {
    let target = target_arguments(state, "PreviewCustomizationChoice")?;
    let Some(character) = creation_character(state)? else {
        return Ok(0);
    };
    let keeps_snapshot = keeps_preview_start(state, character, target)?;
    if !keeps_snapshot {
        restore_preview_start(state)?;
    }
    let start = selection::stored(state, character)?;
    let selection = validation::apply_choice(state, character, &start, target)?;
    selection::store(state, character, selection)?;
    if !keeps_snapshot {
        let key = (character.race, character.sex);
        borrow_state_mut(state)?.customization_memory.preview_start = Some((key, start));
    }
    Ok(0)
}

/// Clean-room answer 518: a new preview goes on from the preview before it if a choice of the
/// snapshot requires another choice of the option that the new preview changes.
fn keeps_preview_start(
    state: &mut LuaState,
    character: Character,
    target: (u32, u32),
) -> LuaResult<bool> {
    let sim = borrow_state(state)?;
    let Some((key, snapshot)) = &sim.customization_memory.preview_start else {
        return Ok(false);
    };
    let mut saved = snapshot.iter().filter(|(option, _)| **option != target.0);
    let same_look = *key == (character.race, character.sex);
    Ok(same_look
        && saved.any(|(&option, &choice)| {
            catalog::requires_other_choice(character, (option, choice), target)
        }))
}

fn clear_preview(state: &mut LuaState) -> LuaResult<u32> {
    let clear_saved_choices = !matches!(stack_val(state, 1), Val::Nil | Val::Bool(false));
    restore_preview_start(state)?;
    if clear_saved_choices {
        let mut sim = borrow_state_mut(state)?;
        sim.customization_memory.forget_choices();
    }
    Ok(0)
}

/// The next read of the selection validates it.
fn restore_preview_start(state: &mut LuaState) -> LuaResult<()> {
    let mut sim = borrow_state_mut(state)?;
    if let Some((key, selection)) = sim.customization_memory.preview_start.take() {
        sim.customization_selections.insert(key, selection);
    }
    Ok(())
}

fn randomize(state: &mut LuaState) -> LuaResult<u32> {
    if let Some(character) = creation_character(state)? {
        let start = selection::stored(state, character)?;
        let selection = selection::randomize(state, character, &start)?;
        selection::store(state, character, selection)?;
    }
    Ok(0)
}

fn mark_choice(state: &mut LuaState) -> LuaResult<u32> {
    let marked = id_argument(state, 1, "MarkCustomizationChoiceAsSeen", "choiceID")?;
    mark_seen(state, |_, choice| choice == marked)
}

fn mark_option(state: &mut LuaState) -> LuaResult<u32> {
    let marked = id_argument(state, 1, "MarkCustomizationOptionAsSeen", "optionID")?;
    mark_seen(state, |option, _| option == marked)
}

fn save_seen(state: &mut LuaState) -> LuaResult<u32> {
    crate::seen_choices::save_marked(&mut *borrow_state_mut(state)?);
    Ok(0)
}
