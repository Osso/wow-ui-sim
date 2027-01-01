//! Professions of the Vanilla, TBC and Wrath trade skill and craft windows.
//!
//! See `docs/specs/classic-professions.md`.

pub use sim_base::c_api::classic_professions::ClassicProfessionState;
pub use sim_base::c_api::classic_professions::ENCHANTING;
pub use sim_base::c_api::classic_professions::EntryMask;
pub use sim_base::c_api::classic_professions::Window;
pub use sim_base::c_api::classic_professions::item_count;
pub mod list;
pub mod trainer;

use crate::c_api::bag_placement::{Placement, plan_placement};
use crate::c_api::crafting_execution::consume_item_stacks;
use crate::c_api::item_count::is_carried_container;
pub use crate::c_api::profession_catalog as catalog;
use crate::lua_api::globals::profession_data::RelativeDifficulty;
use crate::lua_api::globals::profession_data::skill_lines::{LineRank, line_rank};
use crate::lua_api::state::SimState;
use catalog::Recipe;
use sim_inventory::CARRIED_BAG_IDS;
use std::collections::BTreeSet;

pub const BLACKSMITHING: u32 = 164;

/// The rank of the character in the profession.
pub fn rank(sim: &SimState, skill_line: u32) -> u32 {
    line_rank(&sim.crafting, skill_line as i32).current as u32
}

pub fn max_rank(sim: &SimState, skill_line: u32) -> u32 {
    line_rank(&sim.crafting, skill_line as i32).maximum as u32
}

/// Orange, yellow, green or grey at the given skill rank.
pub fn difficulty(recipe: &Recipe, rank: u32) -> &'static str {
    RelativeDifficulty::at_rank(recipe.yellow as i32, recipe.grey as i32, rank as i32).token()
}

/// How often the reagents in the bags allow the recipe.
pub fn available(sim: &SimState, recipe: &Recipe) -> u32 {
    recipe
        .reagents
        .iter()
        .map(|&(item, count)| item_count(sim, item) / count.max(1))
        .min()
        .unwrap_or(0)
}

/// The first required tool that is not in the bags.
pub fn missing_tool(sim: &SimState, recipe: &Recipe) -> Option<&'static catalog::Item> {
    recipe
        .tools
        .iter()
        .find(|&&tool| item_count(sim, tool) == 0)
        .and_then(|&tool| catalog::item(tool))
}

/// What one craft changed.
pub struct Crafted {
    pub bags: BTreeSet<i32>,
    /// The new skill rank, if the craft raised it.
    pub raised_to: Option<u32>,
}

pub fn has_room(sim: &SimState, recipe: &Recipe) -> bool {
    plan_product(sim, recipe).is_some()
}

/// The slots for the product of one craft. An enchantment makes no item.
fn plan_product(sim: &SimState, recipe: &Recipe) -> Option<Placement> {
    let made = if recipe.item == 0 {
        0
    } else {
        items_made(recipe) as i32
    };
    plan_placement(sim, CARRIED_BAG_IDS, recipe.item, made)
}

pub fn items_made(recipe: &Recipe) -> u32 {
    recipe.min_made.max(1)
}

/// Craft once; `None` without room for the product. The caller checked the reagents.
///
/// An orange recipe raises the skill rank; other colors do not. No target item
/// is modeled for enchantments: they only use their reagents.
pub fn craft(sim: &mut SimState, recipe: &Recipe) -> Option<Crafted> {
    let product = plan_product(sim, recipe)?;
    let mut bags = BTreeSet::new();
    for &(item, needed) in &recipe.reagents {
        let stacks = sim.bag_items.iter_mut();
        let carried = stacks.filter(|((bag, _), _)| is_carried_container(*bag));
        consume_item_stacks(carried, item, needed as i32, &mut bags);
    }
    sim.bag_items.retain(|_, item| item.stack_count > 0);
    let slots = product.store(sim);
    bags.extend(slots.into_iter().map(|(bag, _)| bag));
    let raised_to = raise_skill(sim, recipe);
    Some(Crafted { bags, raised_to })
}

fn raise_skill(sim: &mut SimState, recipe: &Recipe) -> Option<u32> {
    let skill_line = recipe.skill_line as i32;
    let LineRank { current, maximum } = line_rank(&sim.crafting, skill_line);
    if current >= maximum || difficulty(recipe, current as u32) != "optimal" {
        return None;
    }
    let current = current + 1;
    let raised = LineRank { current, maximum };
    sim.crafting.skill_ranks.insert(skill_line, raised);
    Some(current as u32)
}
