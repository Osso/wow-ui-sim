//! Blacksmithing recipes of Forever and the Classic clients, from the profession tables.

use super::{ReagentSlot, RecipeEntry};
use crate::c_api::profession_catalog;

const BLACKSMITHING: u32 = 164;
/// The "Classic Blacksmithing" row of `RECIPE_CATEGORIES`.
const CLASSIC_BLACKSMITHING: i32 = 101;

/// The recipes that the character knows without a trainer.
pub(super) fn recipes() -> Vec<RecipeEntry> {
    profession_catalog::recipes(BLACKSMITHING)
        .filter(|recipe| !recipe.from_trainer)
        .map(recipe_from_catalog)
        .collect()
}

fn recipe_from_catalog(recipe: &profession_catalog::Recipe) -> RecipeEntry {
    let reagents = recipe.reagents.iter();
    RecipeEntry {
        recipe_id: recipe.spell as i32,
        name: recipe.name,
        learned: true,
        craftable: true,
        difficulty: 1,
        category_id: CLASSIC_BLACKSMITHING,
        item_level: 1,
        output_item_id: recipe.item,
        output_quantity: recipe.min_made as i32,
        reagents: reagents
            .map(|&(item_id, quantity)| ReagentSlot {
                item_id,
                quantity: quantity as i32,
                dependent_reagents: &[],
            })
            .collect(),
    }
}
