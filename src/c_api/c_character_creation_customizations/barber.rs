//! `C_BarberShop` on the client catalog. It uses the rules and the choice memory of character
//! creation; its selection is the worn look of the player plus the choices made in the chair.

use super::rules::{Character, Rules, Selection};
use super::{catalog, catalog_records, mark_seen, push_categories, selection, validation};
use crate::c_api::c_character_creation::race_id_of_file_name;
use crate::lua_api::game_data::RACE_DATA;
use crate::lua_api::methods::{borrow_state, borrow_state_mut};
use rilua::{LuaResult, vm::state::LuaState};

struct Chair {
    character: Character,
    worn: Selection,
    selection: Selection,
}

/// `None` when the host supplies the list or no character sits in the chair.
fn chair(state: &mut LuaState) -> LuaResult<Option<Chair>> {
    let Some(character) = seated_character(state)? else {
        return Ok(None);
    };
    let worn = selection::stored(state, character)?;
    let mut selection = worn.clone();
    let chosen = borrow_state(state)?.barber_shop.choices.clone();
    selection.extend(
        chosen
            .iter()
            .map(|(&option, &choice)| (option as u32, choice as u32)),
    );
    let selection = selection::settle(state, character, selection)?;
    Ok(Some(Chair {
        character,
        worn,
        selection,
    }))
}

fn seated_character(state: &LuaState) -> LuaResult<Option<Character>> {
    let sim = borrow_state(state)?;
    if sim.barber_shop.available_customizations.is_some() {
        return Ok(None);
    }
    let race = RACE_DATA.get(sim.player.race_index);
    let race = race.and_then(|race| race_id_of_file_name(race.1));
    let sitting = sim.barber_shop.current_character.as_ref();
    Ok(sitting.zip(race).map(|(sitting, race)| Character {
        race,
        sex: i64::from(sitting.sex),
        class: i64::from(sim.player.class_index),
    }))
}

impl Chair {
    fn keep(&self, state: &mut LuaState, selection: &Selection) -> LuaResult<()> {
        let changed = selection
            .iter()
            .filter(|(option, choice)| self.worn.get(option) != Some(choice));
        let choices = changed.map(|(&option, &choice)| (option as i32, choice as i32));
        borrow_state_mut(state)?.barber_shop.choices = choices.collect();
        Ok(())
    }
}

/// Known gap: the forms of a druid or warlock are other models, which the catalog does not have.
pub(crate) fn publish(state: &mut LuaState) -> LuaResult<u32> {
    let Some(chair) = chair(state)? else {
        // VERIFIED (retail-ui85 answer:5): fill failure returns ZERO Lua values (not nil).
        return Ok(0);
    };
    chair.keep(state, &chair.selection)?;
    let records = catalog_records(state, chair.character, &chair.selection)?;
    push_categories(state, records)
}

/// Whether the choice was written; `None` without a catalog list. A choice of the player must
/// be valid, or be blocked only by options that `apply_choice` can change.
pub(crate) fn choose(
    state: &mut LuaState,
    target: (i32, i32),
    by_player: bool,
) -> LuaResult<Option<bool>> {
    let Some(chair) = chair(state)? else {
        return Ok(None);
    };
    let target = (target.0 as u32, target.1 as u32);
    if by_player && !remember_valid_choice(state, &chair, target)? {
        return Ok(Some(false));
    }
    let selection = validation::apply_choice(state, chair.character, &chair.selection, target)?;
    chair.keep(state, &selection)?;
    Ok(Some(true))
}

fn remember_valid_choice(
    state: &mut LuaState,
    chair: &Chair,
    target: (u32, u32),
) -> LuaResult<bool> {
    let mut sim = borrow_state_mut(state)?;
    let Some((option, choice)) = catalog::find(chair.character, target) else {
        return Ok(false);
    };
    let rules = Rules {
        sim: &sim,
        character: chair.character,
        selection: &chair.selection,
    };
    let can_select = rules.can_select(option, choice);
    if can_select {
        sim.customization_memory
            .remember_player_choice(option, choice);
    }
    Ok(can_select)
}

pub(crate) fn randomize(state: &mut LuaState) -> LuaResult<()> {
    if let Some(chair) = chair(state)? {
        let selection = selection::randomize(state, chair.character, &chair.selection)?;
        chair.keep(state, &selection)?;
        let mut sim = borrow_state_mut(state)?;
        sim.barber_shop.has_changes = !sim.barber_shop.choices.is_empty();
    }
    Ok(())
}

pub(crate) fn forget_choices(state: &mut LuaState) -> LuaResult<()> {
    borrow_state_mut(state)?
        .customization_memory
        .forget_choices();
    Ok(())
}

pub(crate) fn mark_choice_seen(state: &mut LuaState, marked: i32) -> LuaResult<u32> {
    mark_seen(state, |_, choice| choice == marked)
}

pub(crate) fn mark_option_seen(state: &mut LuaState, marked: i32) -> LuaResult<u32> {
    mark_seen(state, |option, _| option == marked)
}
