//! Profession and recipe data for the WoW UI simulator.
//!
//! Provides static profession info and Blacksmithing recipes for the crafting panel UI.

pub use sim_base::lua_api::globals::profession_data::PROFESSIONS;
pub use sim_base::lua_api::globals::profession_data::ProfessionInfo;
pub use sim_base::lua_api::globals::profession_data::RECIPE_CATEGORIES;
pub use sim_base::lua_api::globals::profession_data::RECIPES;
pub use sim_base::lua_api::globals::profession_data::ReagentSlot;
pub use sim_base::lua_api::globals::profession_data::RecipeCategory;
pub use sim_base::lua_api::globals::profession_data::RecipeEntry;
pub use sim_base::lua_api::globals::profession_data::RelativeDifficulty;
use sim_base::lua_api::globals::profession_data::flagged_category;
pub use sim_base::lua_api::globals::profession_data::get_category;
pub use sim_base::lua_api::globals::profession_data::get_line_for_recipe;
pub use sim_base::lua_api::globals::profession_data::get_profession;
pub use sim_base::lua_api::globals::profession_data::get_recipe;
pub use sim_base::lua_api::globals::profession_data::is_recipe_known;
#[cfg(any(
    feature = "retail-12-1-5",
    feature = "client-wowforever",
    feature = "client-mists"
))]
#[cfg(feature = "client-mists")]
pub(crate) use sim_base::lua_api::globals::profession_data::recipe_chat_link;
use std::collections::HashSet;
pub mod skill_lines;

use crate::lua_api::state_types::crafting::CraftingState;
use skill_lines::ProfessionLine;

pub fn get_profession_by_index(index: usize) -> Option<&'static ProfessionInfo> {
    PROFESSIONS.get(index)
}

pub fn get_profession_for_recipe(recipe_id: i32) -> Option<&'static ProfessionInfo> {
    let line = get_recipe(recipe_id)?.profession_line;
    PROFESSIONS
        .iter()
        .find(|profession| profession.skill_line_id == line)
}

pub fn get_all_recipe_ids() -> Vec<i32> {
    RECIPES.iter().map(|r| r.recipe_id).collect()
}

/// The recipes of the open profession; all recipes while none is open (simulator rule).
pub fn listed_recipes(crafting: &CraftingState) -> impl Iterator<Item = &'static RecipeEntry> {
    let open = crafting.active_base_profession_id;
    RECIPES
        .iter()
        .filter(move |recipe| open.is_none_or(|line| recipe.profession_line == line))
}

/// The primary categories: the roots of the recipes and the flagged categories of the learned
/// lines, by order, then by name.
///
/// VERIFIED on Retail (clean-room answer 150, item 5). UNKNOWN: the native comparison of names;
/// this one compares bytes. VERIFIED on Retail and Forever (answer 159, A.4): the selected line of
/// an expansion does not filter the list. VERIFIED on Retail (answer 166): a flagged category can
/// have a parent. UNKNOWN: which lines stay after the native client removes lines by their
/// abilities; this list keeps each line with a rank.
pub fn get_primary_category_ids(
    crafting: &CraftingState,
    base: &'static ProfessionInfo,
) -> Vec<i32> {
    let profession = ProfessionLine::of_base(base);
    let recipe_roots = RECIPES
        .iter()
        .filter(|recipe| recipe.is_in_line(profession))
        .filter_map(|recipe| root_category(recipe.category_id));
    let flagged = skill_lines::learned_line_ids(crafting, base)
        .into_iter()
        .filter_map(flagged_category)
        .map(|category| category.category_id);
    let primary: HashSet<i32> = recipe_roots.chain(flagged).collect();
    let mut categories: Vec<&RecipeCategory> = RECIPE_CATEGORIES
        .iter()
        .filter(|category| primary.contains(&category.category_id))
        .collect();
    categories.sort_by_key(|category| (category.ui_order, category.name));
    categories
        .iter()
        .map(|category| category.category_id)
        .collect()
}

/// The children of a category that hold recipes of the profession, in display order.
pub fn sub_category_ids(base: &'static ProfessionInfo, parent_id: i32) -> Vec<i32> {
    let profession = ProfessionLine::of_base(base);
    let recipes = RECIPES
        .iter()
        .filter(|recipe| recipe.is_in_line(profession));
    let used: HashSet<i32> = recipes
        .flat_map(|recipe| {
            let first = get_category(recipe.category_id);
            std::iter::successors(first, |category| get_category(category.parent_category_id))
        })
        .map(|category| category.category_id)
        .collect();
    let mut children: Vec<&RecipeCategory> = RECIPE_CATEGORIES
        .iter()
        .filter(|row| parent_id > 0 && row.parent_category_id == parent_id)
        .filter(|row| used.contains(&row.category_id))
        .collect();
    children.sort_by_key(|category| (category.ui_order, category.name));
    children
        .iter()
        .map(|category| category.category_id)
        .collect()
}

fn root_category(category_id: i32) -> Option<i32> {
    let category = get_category(category_id)?;
    match category.parent_category_id {
        0 => Some(category_id),
        parent => root_category(parent),
    }
}

/// The profession line and the expansion line of `OPEN_RECIPE_RESPONSE`.
///
/// VERIFIED on Retail and Forever (clean-room answer 159, A.3): the walk goes from the category of
/// the recipe through its parents. Each category sets the first line. A category with a parent sets
/// the second line if its line is not the line of the ability. Without one of them: no event.
pub fn opened_recipe_lines(recipe_id: i32) -> Option<(i32, i32)> {
    let ability_line = get_profession_for_recipe(recipe_id)?.skill_line_id;
    let (mut profession, mut expansion) = (0, 0);
    let mut next = get_category(get_recipe(recipe_id)?.category_id);
    while let Some(category) = next {
        profession = category.skill_line;
        if category.skill_line != ability_line && category.parent_category_id != 0 {
            expansion = category.skill_line;
        }
        next = get_category(category.parent_category_id);
    }
    (profession != 0 && expansion != 0).then_some((profession, expansion))
}

/// Find the dependent reagents declared for `item_id` across all recipes.
///
/// `C_TradeSkillUI.GetDependentReagents(reagent)` is the API surface; the
/// dependency is intrinsic to the reagent item (not the recipe slot), so the
/// first matching slot wins. Returns `&[]` for items with no declared
/// dependents (the common case).
pub fn find_reagent_dependents(item_id: u32) -> &'static [ReagentSlot] {
    RECIPES
        .iter()
        .flat_map(|r| r.reagents.iter())
        .find(|slot| slot.item_id == item_id)
        .map(|slot| slot.dependent_reagents)
        .unwrap_or(&[])
}
