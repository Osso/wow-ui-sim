//! Recipes of the professions of Forever and the Classic clients, from the profession tables.

use super::{PROFESSIONS, ReagentSlot, RecipeEntry};
use crate::c_api::profession_catalog;
pub(super) use crate::c_api::profession_catalog::TABLE;

/// The recipes that the character knows without a trainer.
pub(super) fn recipes() -> Vec<RecipeEntry> {
    PROFESSIONS
        .iter()
        .flat_map(|profession| profession_catalog::recipes(profession.skill_line_id as u32))
        .filter(|recipe| !recipe.from_trainer)
        .map(recipe_from_catalog)
        .collect()
}

fn recipe_from_catalog(recipe: &profession_catalog::Recipe) -> RecipeEntry {
    let reagents = recipe.reagents.iter();
    RecipeEntry {
        recipe_id: recipe.spell as i32,
        name: recipe.name,
        craftable: true,
        yellow_rank: recipe.yellow as i32,
        grey_rank: recipe.grey as i32,
        skill_ups: recipe.skill_ups as i32,
        skill_line_id: recipe.skill_up_line.unwrap_or(recipe.skill_line) as i32,
        profession_line: recipe.skill_line as i32,
        category_id: recipe.category as i32,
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
        focus: recipe.focus,
        // These clients have no crafted qualities.
        quality_items: Vec::new(),
    }
}
