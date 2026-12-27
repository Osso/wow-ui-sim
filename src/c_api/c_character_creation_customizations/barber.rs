//! The client catalog for `C_BarberShop`: the worn look of the player plus the choices made in
//! the chair.

use super::rules::{Character, Selection};
use super::{catalog_records, push_categories, selection};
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
