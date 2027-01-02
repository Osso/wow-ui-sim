//! `C_BarberShop` on the client catalog. It uses the rules and the choice memory of character
//! creation; its selection is the worn look of the player plus the choices made in the chair.

use super::catalog::FormRow;
use super::rules::{Character, Rules, Selection};
use super::{
    Category, PublishedValue, catalog, finalize, mark_seen, push_category, push_sequence,
    selection, validation,
};
use crate::c_api::c_character_creation::{race_id_of_file_name, race_identity};
use crate::lua_api::game_data::RACE_DATA;
use crate::lua_api::methods::{borrow_state, borrow_state_mut};
use crate::lua_api::state::{BarberShopCharacterData, SimState};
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
    let race = player_race(&sim);
    let sitting = sim.barber_shop.current_character.as_ref();
    let Some((sitting, race)) = sitting.zip(race) else {
        return Ok(None);
    };
    let character = Character {
        race,
        sex: i64::from(sitting.sex),
        class: i64::from(sim.player.class_index),
        model: None,
    };
    Ok(Some(Character {
        model: viewed_model(&sim, character),
        ..character
    }))
}

fn forms_of(sim: &SimState, character: Character) -> Vec<&'static FormRow> {
    catalog::offered_forms(&Rules {
        sim,
        character,
        selection: &Selection::new(),
    })
}

/// INFERRED: a model that is no form of the player shows the body of the race.
fn viewed_model(sim: &SimState, character: Character) -> Option<u32> {
    let viewed = u32::try_from(sim.barber_shop.viewing_chr_model?).ok()?;
    let forms = forms_of(sim, character);
    forms
        .iter()
        .any(|form| form.model == viewed)
        .then_some(viewed)
}

/// The model of a shapeshift form that the player has.
pub(crate) fn model_of_form(state: &LuaState, form_id: i32) -> LuaResult<Option<i32>> {
    let (Some(character), Ok(form_id)) = (seated_character(state)?, u32::try_from(form_id)) else {
        return Ok(None);
    };
    let forms = forms_of(&*borrow_state(state)?, character);
    let form = forms
        .iter()
        .find(|form| catalog::is_shapeshift(form, form_id));
    Ok(form.map(|form| form.model as i32))
}

fn player_race(sim: &SimState) -> Option<i64> {
    let race = RACE_DATA.get(sim.player.race_index)?;
    race_id_of_file_name(race.1)
}

/// The chair follows the events that the host sends: the player sits down before the listeners
/// of the open event run and stands up after those of the close event.
/// A character that the host supplied keeps its place.
pub fn before_host_event(state: &mut LuaState, event: &str) -> LuaResult<()> {
    if event != "BARBER_SHOP_OPEN" || borrow_state(state)?.barber_shop.current_character.is_some() {
        return Ok(());
    }
    let player = player_character(state)?;
    borrow_state_mut(state)?.barber_shop.current_character = player;
    Ok(())
}

pub fn after_host_event(state: &mut LuaState, event: &str) -> LuaResult<()> {
    if event == "BARBER_SHOP_CLOSE" {
        let mut sim = borrow_state_mut(state)?;
        sim.barber_shop.discard();
        sim.barber_shop.current_character = None;
        sim.barber_shop.viewing_chr_model = None;
    }
    Ok(())
}

/// Known gap: the other form of a Worgen or Dracthyr is not given.
fn player_character(state: &LuaState) -> LuaResult<Option<BarberShopCharacterData>> {
    let (race, sex) = {
        let sim = borrow_state(state)?;
        // `UnitSex` is `Enum.UnitSex` plus two.
        (player_race(&sim), sim.player.sex - 2)
    };
    let Some(race) = race else {
        return Ok(None);
    };
    let identity = race_identity(state, race, sex == 1)?;
    Ok(identity.map(|identity| BarberShopCharacterData {
        name: identity.name.into(),
        file_name: identity.file_name.into(),
        alternate_form_race: None,
        create_screen_icon_atlas: identity.icon_atlas.unwrap_or_default().into(),
        sex,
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

/// The categories of the shown model and the forms of the player, the shown one first.
pub(crate) fn publish(state: &mut LuaState) -> LuaResult<u32> {
    let Some(chair) = chair(state)? else {
        // VERIFIED (retail-ui85 answer:5): fill failure returns ZERO Lua values (not nil).
        return Ok(0);
    };
    chair.keep(state, &chair.selection)?;
    let mut records = {
        let sim = borrow_state(state)?;
        let rules = Rules {
            sim: &sim,
            character: chair.character,
            selection: &chair.selection,
        };
        catalog::categories(&rules, &catalog::offered_forms(&rules))
    };
    finalize(&mut records);
    if let Some(model) = chair.character.model {
        move_to_front(&mut records, model);
    }
    push_sequence(state, &records, push_category);
    Ok(1)
}

/// VERIFIED (answer 692 E1): after the sort. INFERRED: the order numbers stay.
fn move_to_front(records: &mut [Category], model: u32) {
    let is_shown = |(key, value): &(String, PublishedValue)| {
        key == "chrModelID"
            && matches!(value, PublishedValue::Number(id) if *id == f64::from(model))
    };
    let shown = records
        .iter()
        .position(|row| row.fields.iter().any(is_shown));
    if let Some(shown) = shown {
        records[..=shown].rotate_right(1);
    }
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
