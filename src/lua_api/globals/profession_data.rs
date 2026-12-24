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
    /// Skill rank at which the recipe turns yellow.
    pub yellow_rank: i32,
    /// Skill rank at which the recipe turns grey.
    pub grey_rank: i32,
    pub skill_ups: i32,
    /// Row of `TradeSkillCategory`; zero without one.
    pub category_id: i32,
    pub item_level: i32,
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

/// The trade skill categories of the listed recipes and their parents, by ID.
/// Empty on Era, Anniversary and Wrath: these clients have no category table.
pub static RECIPE_CATEGORIES: LazyLock<Vec<RecipeCategory>> = LazyLock::new(|| {
    let rows = client_recipes::TABLE.lines();
    rows.filter_map(|row| row.strip_prefix("C\t"))
        .map(parse_category)
        .collect()
});

fn parse_category(row: &'static str) -> RecipeCategory {
    let columns: Vec<&'static str> = row.split('\t').collect();
    let &[id, parent, order, name] = columns.as_slice() else {
        panic!("generated category row: {row}");
    };
    let number = |value: &str| value.parse().expect("generated category number");
    RecipeCategory {
        category_id: number(id),
        name,
        parent_category_id: number(parent),
        ui_order: number(order),
    }
}

/// `Enum.TradeskillRelativeDifficulty`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RelativeDifficulty {
    Optimal = 0,
    Medium = 1,
    Easy = 2,
    Trivial = 3,
}

impl RelativeDifficulty {
    /// The color of a recipe at a skill rank.
    ///
    /// VERIFIED on Retail (clean-room answer 150, item 1): the ranks are
    /// `TrivialSkillLineRankLow` and `TrivialSkillLineRankHigh`. INFERRED on the other clients.
    pub fn at_rank(yellow: i32, grey: i32, rank: i32) -> Self {
        let yellow = if yellow == 0 {
            (grey - 25).max(0)
        } else {
            yellow
        };
        if rank >= grey {
            Self::Trivial
        } else if rank >= (yellow + grey) / 2 {
            Self::Easy
        } else if rank >= yellow {
            Self::Medium
        } else {
            Self::Optimal
        }
    }

    /// The name in the trade skill and craft APIs of the Classic clients.
    pub fn token(self) -> &'static str {
        match self {
            Self::Optimal => "optimal",
            Self::Medium => "medium",
            Self::Easy => "easy",
            Self::Trivial => "trivial",
        }
    }
}

impl RecipeEntry {
    /// The native client uses the rank of the skill line of the ability (clean-room answer 150,
    /// item 4). The simulator has one rank for the recipes of all expansions.
    pub fn relative_difficulty(&self) -> RelativeDifficulty {
        let rank = get_profession_for_recipe(self.recipe_id).map_or(0, |skill| skill.skill_level);
        RelativeDifficulty::at_rank(self.yellow_rank, self.grey_rank, rank)
    }

    /// VERIFIED on Retail (clean-room answer 150, item 3): only the rank of the skill line
    /// counts, not the difficulty and not whether the recipe is learned.
    pub fn can_skill_up(&self) -> bool {
        get_profession_for_recipe(self.recipe_id)
            .is_some_and(|skill| skill.skill_level > 0 && skill.skill_level < skill.max_skill_level)
    }

    /// The skill points of one craft, at most 1 below the difficulty Optimal (item 3).
    pub fn num_skill_ups(&self) -> i32 {
        match self.relative_difficulty() {
            RelativeDifficulty::Optimal => self.skill_ups,
            _ => self.skill_ups.min(1),
        }
    }
}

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

/// The categories without a parent, by order, then by name.
///
/// VERIFIED on Retail (clean-room answer 150, item 5). UNKNOWN: the native comparison of names;
/// this one compares bytes.
pub fn get_top_level_category_ids() -> Vec<i32> {
    let mut roots: Vec<&RecipeCategory> = RECIPE_CATEGORIES
        .iter()
        .filter(|category| category.parent_category_id == 0)
        .collect();
    roots.sort_by_key(|category| (category.ui_order, category.name));
    roots.iter().map(|category| category.category_id).collect()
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

#[cfg(test)]
mod tests {
    use super::RelativeDifficulty::{self, Easy, Medium, Optimal, Trivial};

    #[test]
    fn a_low_rank_of_zero_is_25_below_the_high_rank() {
        let colors =
            [74, 75, 86, 87, 99, 100].map(|rank| RelativeDifficulty::at_rank(0, 100, rank));
        assert_eq!(colors, [Optimal, Medium, Medium, Easy, Easy, Trivial]);
        assert_eq!(RelativeDifficulty::at_rank(0, 20, 0), Medium);
    }
}
