//! Glue customization projection from the pinned DB2 exports of the client.

use super::Category;
use super::rules::Character;
use super::rules::Rules;
use super::rules::is_new;
use crate::lua_api::SimState;
use sim_base::c_api::c_character_creation_customizations::catalog::CATALOG;
pub(super) use sim_base::c_api::c_character_creation_customizations::catalog::ChoiceRow;
pub(super) use sim_base::c_api::c_character_creation_customizations::catalog::OptionRow;
pub(super) use sim_base::c_api::c_character_creation_customizations::catalog::options_of;
pub(super) use sim_base::c_api::c_character_creation_customizations::catalog::requirement;
use std::collections::BTreeMap;

/// The option of the character's model and its choice.
pub(super) fn find(
    character: Character,
    (option, choice): (u32, u32),
) -> Option<(&'static OptionRow, &'static ChoiceRow)> {
    let mut options = options_of(character).iter();
    let option = options.find(|row| row.id == option)?;
    let choice = option.choices.iter().find(|row| row.id == choice)?;
    Some((option, choice))
}

/// Whether the choice `saved` directly requires choices of the option of `new`, but not `new`.
pub(super) fn requires_other_choice(
    character: Character,
    saved: (u32, u32),
    new: (u32, u32),
) -> bool {
    let row = find(character, saved).and_then(|(_, choice)| requirement(choice.req));
    let mut required = row.into_iter().flat_map(|row| &row.choices);
    required.any(|(option, choices)| *option == new.0 && !choices.contains(&new.1))
}

/// The option and choice IDs of all models that count as new.
pub(super) fn new_choices(sim: &SimState) -> Vec<(i32, i32)> {
    let options = CATALOG.options.values().flatten();
    let choices = options.flat_map(|option| option.choices.iter().map(move |row| (option, row)));
    choices
        .filter(|(_, choice)| is_new(sim, choice))
        .map(|(option, choice)| (option.id as i32, choice.id as i32))
        .collect()
}

pub(super) fn categories(rules: &Rules) -> Vec<Category> {
    let mut by_category = BTreeMap::<_, Vec<_>>::new();
    for option in options_of(rules.character) {
        if let Some(listed) = option.list(rules) {
            by_category.entry(option.category).or_default().push(listed);
        }
    }
    CATALOG
        .categories
        .iter()
        .filter_map(|row| Some(row.publish(by_category.remove(&row.id)?)))
        .collect()
}
