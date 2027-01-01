//! Profession and recipe data for the WoW UI simulator.
//!
//! Provides static profession info and Blacksmithing recipes for the crafting panel UI.

use std::collections::HashSet;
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
pub mod skill_lines;

use crate::lua_api::state_types::crafting::CraftingState;
use skill_lines::{LineRank, ProfessionLine, line_rank};

/// A profession known by the player. Its rank is in `skill_lines`.
pub struct ProfessionInfo {
    pub profession_id: i32,
    pub profession: i32,
    pub skill_line_id: i32,
    pub name: &'static str,
    pub skill_modifier: i32,
    pub icon: i32,
}

/// A recipe category.
pub struct RecipeCategory {
    pub category_id: i32,
    pub name: &'static str,
    pub parent_category_id: i32,
    pub ui_order: i32,
    pub skill_line: i32,
    pub has_progress_bar: bool,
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
    pub craftable: bool,
    /// Skill rank at which the recipe turns yellow.
    pub yellow_rank: i32,
    /// Skill rank at which the recipe turns grey.
    pub grey_rank: i32,
    pub skill_ups: i32,
    /// The line whose rank decides the difficulty: the skill-up line of the ability if it has one,
    /// else its own line. VERIFIED on Retail (clean-room answer 150, item 4).
    pub skill_line_id: i32,
    /// The line of the profession that has the recipe.
    pub profession_line: i32,
    /// Row of `TradeSkillCategory`; zero without one.
    pub category_id: i32,
    pub item_level: i32,
    pub output_item_id: u32,
    pub output_quantity: i32,
    pub reagents: Vec<ReagentSlot>,
    /// Spell focus such as an anvil; empty when none is needed.
    pub focus: &'static str,
    /// The products from the lowest quality to the highest; empty without quality tiers.
    pub quality_items: Vec<u32>,
}

pub static PROFESSIONS: &[ProfessionInfo] = &[
    ProfessionInfo {
        profession_id: 164,
        profession: 1,
        skill_line_id: 164,
        name: "Blacksmithing",
        skill_modifier: 0,
        icon: 136241,
    },
    ProfessionInfo {
        profession_id: 186,
        profession: 6,
        skill_line_id: 186,
        name: "Mining",
        skill_modifier: 0,
        icon: 136248,
    },
];

/// The trade skill categories of the listed recipes, their parents and those of Mining, by ID.
/// Empty on Era, Anniversary and Wrath: these clients have no category table.
pub static RECIPE_CATEGORIES: LazyLock<Vec<RecipeCategory>> = LazyLock::new(|| {
    let rows = client_recipes::TABLE.lines();
    rows.filter_map(|row| row.strip_prefix("C\t"))
        .map(parse_category)
        .collect()
});

fn parse_category(row: &'static str) -> RecipeCategory {
    let columns: Vec<&'static str> = row.split('\t').collect();
    let &[id, parent, order, name, line, progress_bar] = columns.as_slice() else {
        panic!("generated category row: {row}");
    };
    let number = |value: &str| value.parse().expect("generated category number");
    RecipeCategory {
        category_id: number(id),
        name,
        parent_category_id: number(parent),
        ui_order: number(order),
        skill_line: number(line),
        has_progress_bar: progress_bar == "1",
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
    fn rank(&self, crafting: &CraftingState) -> LineRank {
        line_rank(crafting, self.skill_line_id)
    }

    pub fn relative_difficulty(&self, crafting: &CraftingState) -> RelativeDifficulty {
        RelativeDifficulty::at_rank(
            self.yellow_rank,
            self.grey_rank,
            self.rank(crafting).current,
        )
    }

    /// VERIFIED on Retail (clean-room answer 150, item 3): only the rank of the skill line
    /// counts, not the difficulty and not whether the recipe is learned.
    pub fn can_skill_up(&self, crafting: &CraftingState) -> bool {
        let rank = self.rank(crafting);
        rank.current > 0 && rank.current < rank.maximum
    }

    /// The skill points of one craft, at most 1 below the difficulty Optimal (item 3).
    pub fn num_skill_ups(&self, crafting: &CraftingState) -> i32 {
        match self.relative_difficulty(crafting) {
            RelativeDifficulty::Optimal => self.skill_ups,
            _ => self.skill_ups.min(1),
        }
    }

    pub fn is_in_line(&self, line: ProfessionLine) -> bool {
        line.id == self.skill_line_id || line.id == self.profession_line
    }
}

/// The recipes of the active client: Blacksmithing first, then Mining. Retail and PTR have none of
/// Mining.
pub static RECIPES: LazyLock<Vec<RecipeEntry>> = LazyLock::new(client_recipes::recipes);

pub fn get_profession(profession_id: i32) -> Option<&'static ProfessionInfo> {
    PROFESSIONS
        .iter()
        .find(|p| p.profession_id == profession_id)
}

pub fn get_profession_by_index(index: usize) -> Option<&'static ProfessionInfo> {
    PROFESSIONS.get(index)
}

pub fn get_recipe(recipe_id: i32) -> Option<&'static RecipeEntry> {
    RECIPES.iter().find(|r| r.recipe_id == recipe_id)
}

/// The modeled legacy recipe hyperlink, shared by the original recipe consumers.
#[cfg(any(
    feature = "retail-12-1-5",
    feature = "client-wowforever",
    feature = "client-mists"
))]
pub(crate) fn recipe_chat_link(recipe: &RecipeEntry) -> String {
    format!(
        "|cff71d5ff|Henchant:{}|h[{}]|h|r",
        recipe.recipe_id, recipe.name
    )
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

/// The character starts with the recipes of the table.
pub fn is_recipe_known(crafting: &CraftingState, recipe_id: i32) -> bool {
    let changed = crafting.recipe_knowledge.get(&recipe_id).copied();
    changed.unwrap_or_else(|| get_recipe(recipe_id).is_some())
}

/// The line of the recipe: of its expansion, if the client has such lines.
pub fn get_line_for_recipe(recipe_id: i32) -> Option<ProfessionLine> {
    get_recipe(recipe_id).and_then(|recipe| skill_lines::find_line(recipe.skill_line_id))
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

/// The first category of the skill line, if it has the progress bar flag.
///
/// VERIFIED on Retail (clean-room answer 166): a first category without the flag ends the search.
/// INFERRED: "first" is the lowest ID among the generated rows.
fn flagged_category(skill_line: i32) -> Option<&'static RecipeCategory> {
    RECIPE_CATEGORIES
        .iter()
        .find(|category| category.skill_line == skill_line)
        .filter(|category| category.has_progress_bar)
}

fn root_category(category_id: i32) -> Option<i32> {
    let category = get_category(category_id)?;
    match category.parent_category_id {
        0 => Some(category_id),
        parent => root_category(parent),
    }
}

/// The skill lines under which the client files the learned recipes: the line of the parent of the
/// recipe's category, or of the category without one. "Learned" is [`is_recipe_known`].
/// VERIFIED on Retail and Forever (clean-room answer 233, d), INFERRED on PTR.
fn learned_recipe_lines(crafting: &CraftingState) -> HashSet<i32> {
    RECIPES
        .iter()
        .filter(|recipe| is_recipe_known(crafting, recipe.recipe_id))
        .filter_map(|recipe| get_category(recipe.category_id))
        .filter_map(|category| match category.parent_category_id {
            0 => Some(category),
            parent => get_category(parent),
        })
        .map(|category| category.skill_line)
        .collect()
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
    RECIPES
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
