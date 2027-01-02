//! Glue customization projection from the pinned DB2 exports of the client.

use super::rules::Character;
use super::rules::Rules;
use super::rules::is_new;
use super::{Category, PublishedValue, set_field};
use crate::lua_api::SimState;
use sim_base::c_api::c_character_creation_customizations::catalog::CATALOG;
pub(super) use sim_base::c_api::c_character_creation_customizations::catalog::ChoiceRow;
pub(super) use sim_base::c_api::c_character_creation_customizations::catalog::FormRow;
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

/// The forms that the player can change in the barber shop.
pub(super) fn offered_forms(rules: &Rules) -> Vec<&'static FormRow> {
    let forms = CATALOG.forms.iter();
    forms.filter(|form| rules.offers_form(form)).collect()
}

/// The model whose category stands for this shapeshift form. Demons have form 0.
pub(super) fn model_of_form(form_id: u32) -> Option<i32> {
    let mut categories = CATALOG.categories.iter();
    let category = categories.find(|row| row.form_id == form_id && form_id != 0)?;
    let mut forms = CATALOG.forms.iter();
    let form = forms.find(|form| form.category == category.id)?;
    Some(form.model as i32)
}

pub(super) fn knows_model(model: u32) -> bool {
    CATALOG.model_ids.contains(&model)
}

/// The categories of the shown model, and one for each of `forms`.
pub(super) fn categories(rules: &Rules, forms: &[&FormRow]) -> Vec<Category> {
    let mut by_category = BTreeMap::<_, Vec<_>>::new();
    for option in options_of(rules.character) {
        if let Some(listed) = option.list(rules) {
            by_category.entry(option.category).or_default().push(listed);
        }
    }
    for form in forms {
        by_category.entry(form.category).or_default();
    }
    let rows = CATALOG.categories.iter();
    rows.filter_map(|row| {
        let mut category = row.publish(by_category.remove(&row.id)?);
        if let Some(form) = forms.iter().find(|form| form.category == row.id) {
            mark_form(&mut category, form);
        }
        Some(category)
    })
    .collect()
}

/// INFERRED: `needsNativeFormCategory` is true. The stock UI then shows the button that goes
/// back to the body of the race.
fn mark_form(category: &mut Category, form: &FormRow) {
    let fields = &mut category.fields;
    let model = PublishedValue::Number(f64::from(form.model));
    set_field(fields, "chrModelID", model);
    set_field(fields, "subcategory", PublishedValue::Boolean(false));
    let native = PublishedValue::Boolean(true);
    set_field(fields, "needsNativeFormCategory", native);
}
