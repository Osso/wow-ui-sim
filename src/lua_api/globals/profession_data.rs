//! Profession and recipe data for the WoW UI simulator.
//!
//! Provides static profession info and Blacksmithing recipes for the crafting panel UI.

use std::sync::LazyLock;

#[cfg_attr(
    any(feature = "client-retail", feature = "client-ptr"),
    path = "profession_data/retail_recipes.rs"
)]
#[cfg_attr(
    not(any(feature = "client-retail", feature = "client-ptr")),
    path = "profession_data/catalog_recipes.rs"
)]
mod client_recipes;

/// A profession known by the player.
pub struct ProfessionInfo {
    pub profession_id: i32,
    pub profession: i32,
    pub skill_line_id: i32,
    pub name: &'static str,
    pub parent_profession_name: &'static str,
    pub skill_level: i32,
    pub max_skill_level: i32,
    pub skill_modifier: i32,
    pub icon: i32,
}

/// A recipe category.
pub struct RecipeCategory {
    pub category_id: i32,
    pub name: &'static str,
    pub parent_category_id: i32,
    pub ui_order: i32,
}

/// A reagent requirement for a recipe.
///
/// `dependent_reagents` lists items that must also be allocated when this
/// reagent is allocated — e.g. a Crest's required Spark of Omens. The
/// crafting form refuses to craft when any dependent is missing
/// (`ProfessionsRecipeTransactionMixin:HasMissingDependentReagents`).
#[derive(Clone)]
pub struct ReagentSlot {
    pub item_id: u32,
    pub quantity: i32,
    pub dependent_reagents: &'static [ReagentSlot],
}

/// A crafting recipe.
#[derive(Clone)]
pub struct RecipeEntry {
    pub recipe_id: i32,
    pub name: &'static str,
    pub learned: bool,
    pub craftable: bool,
    pub difficulty: i32,
    pub category_id: i32,
    pub item_level: i32,
    /// 0 for three modeled Retail recipes without an output item.
    pub output_item_id: u32,
    pub output_quantity: i32,
    pub reagents: Vec<ReagentSlot>,
}

pub static PROFESSIONS: &[ProfessionInfo] = &[
    ProfessionInfo {
        profession_id: 164,
        profession: 1,
        skill_line_id: 164,
        name: "Blacksmithing",
        parent_profession_name: "",
        skill_level: 80,
        max_skill_level: 100,
        skill_modifier: 0,
        icon: 136241,
    },
    ProfessionInfo {
        profession_id: 186,
        profession: 6,
        skill_line_id: 186,
        name: "Mining",
        parent_profession_name: "",
        skill_level: 90,
        max_skill_level: 100,
        skill_modifier: 0,
        icon: 136248,
    },
];

const fn recipe_category(category_id: i32, name: &'static str, ui_order: i32) -> RecipeCategory {
    RecipeCategory {
        category_id,
        name,
        parent_category_id: 0,
        ui_order,
    }
}

pub static RECIPE_CATEGORIES: &[RecipeCategory] = &[
    recipe_category(101, "Classic Blacksmithing", 1),
    recipe_category(102, "Outland Blacksmithing", 2),
    recipe_category(103, "Northrend Blacksmithing", 3),
    recipe_category(104, "Cataclysm Blacksmithing", 4),
    recipe_category(105, "Pandaria Blacksmithing", 5),
    recipe_category(106, "Draenor Blacksmithing", 6),
    recipe_category(107, "Legion Blacksmithing", 7),
    recipe_category(108, "Kul Tiran Blacksmithing", 8),
    recipe_category(109, "Shadowlands Blacksmithing", 9),
    recipe_category(110, "Dragon Isles Blacksmithing", 10),
    recipe_category(111, "Khaz Algar Blacksmithing", 11),
    recipe_category(112, "Midnight Blacksmithing", 12),
    recipe_category(1, "Armor", 20),
    recipe_category(2, "Weapons", 21),
    recipe_category(3, "Reagents", 22),
    recipe_category(4, "Miscellaneous", 23),
];

/// The recipes of the active client.
pub static BLACKSMITHING_RECIPES: LazyLock<Vec<RecipeEntry>> =
    LazyLock::new(client_recipes::recipes);

pub fn get_profession(profession_id: i32) -> Option<&'static ProfessionInfo> {
    PROFESSIONS
        .iter()
        .find(|p| p.profession_id == profession_id)
}

pub fn get_profession_by_skill_line_id(skill_line_id: i32) -> Option<&'static ProfessionInfo> {
    PROFESSIONS
        .iter()
        .find(|p| p.skill_line_id == skill_line_id)
}

pub fn get_profession_by_index(index: usize) -> Option<&'static ProfessionInfo> {
    PROFESSIONS.get(index)
}

pub fn get_recipe(recipe_id: i32) -> Option<&'static RecipeEntry> {
    BLACKSMITHING_RECIPES
        .iter()
        .find(|r| r.recipe_id == recipe_id)
}

/// The modeled legacy recipe hyperlink, shared by the original recipe consumers.
#[cfg(any(
    feature = "client-retail",
    feature = "client-wowforever",
    feature = "client-mists"
))]
pub(crate) fn recipe_chat_link(recipe: &RecipeEntry) -> String {
    format!(
        "|cff71d5ff|Henchant:{}|h[{}]|h|r",
        recipe.recipe_id, recipe.name
    )
}

/// The current recipe catalog contains only Blacksmithing entries.
pub fn get_profession_for_recipe(recipe_id: i32) -> Option<&'static ProfessionInfo> {
    get_recipe(recipe_id).and_then(|_| get_profession_by_index(0))
}

pub fn get_all_recipe_ids() -> Vec<i32> {
    BLACKSMITHING_RECIPES.iter().map(|r| r.recipe_id).collect()
}

pub fn get_filtered_recipe_ids() -> Vec<i32> {
    BLACKSMITHING_RECIPES
        .iter()
        .filter(|r| r.learned)
        .map(|r| r.recipe_id)
        .collect()
}

pub fn get_category_ids() -> Vec<i32> {
    RECIPE_CATEGORIES
        .iter()
        .map(|category| category.category_id)
        .collect()
}

pub fn get_category(category_id: i32) -> Option<&'static RecipeCategory> {
    RECIPE_CATEGORIES
        .iter()
        .find(|c| c.category_id == category_id)
}

/// Find the dependent reagents declared for `item_id` across all recipes.
///
/// `C_TradeSkillUI.GetDependentReagents(reagent)` is the API surface; the
/// dependency is intrinsic to the reagent item (not the recipe slot), so the
/// first matching slot wins. Returns `&[]` for items with no declared
/// dependents (the common case).
pub fn find_reagent_dependents(item_id: u32) -> &'static [ReagentSlot] {
    BLACKSMITHING_RECIPES
        .iter()
        .flat_map(|r| r.reagents.iter())
        .find(|slot| slot.item_id == item_id)
        .map(|slot| slot.dependent_reagents)
        .unwrap_or(&[])
}
