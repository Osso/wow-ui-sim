//! Professions of the Vanilla, TBC and Wrath trade skill and craft windows.
//!
//! See `docs/specs/classic-professions.md`.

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
pub const ENCHANTING: u32 = 333;

/// Selection, collapsed headers and filters of one profession window.
#[derive(Debug, Default)]
pub struct Window {
    pub selected: Option<u32>,
    pub collapsed: BTreeSet<String>,
    /// One-based index into the subclass names; zero shows all.
    pub subclass: usize,
    /// One-based index into the inventory slot names; zero shows all.
    pub slot: usize,
    pub name_filter: String,
    pub levels: (u32, u32),
    pub makeable_only: bool,
    /// Hide the recipes that no longer raise the skill.
    pub skill_ups_only: bool,
}

#[derive(Debug, Default)]
pub struct ClassicProfessionState {
    /// Profession of the trade skill window; kept after the window closes.
    pub trade_line: Option<u32>,
    pub trade: Window,
    /// Profession of the craft window (Vanilla and TBC enchanting).
    pub craft_line: Option<u32>,
    pub craft: Window,
    /// Recipes that a trainer taught.
    pub learned: BTreeSet<u32>,
    pub trainer: trainer::TrainerWindow,
    #[cfg(not(feature = "client-wrath"))]
    pub trainer_filters: trainer::ShownTypes,
}

impl ClassicProfessionState {
    pub fn knows(&self, recipe: &Recipe) -> bool {
        !recipe.from_trainer || self.learned.contains(&recipe.spell)
    }

    pub fn known_recipes(&self, skill_line: u32) -> impl Iterator<Item = &'static Recipe> {
        catalog::recipes(skill_line).filter(|recipe| self.knows(recipe))
    }
}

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

pub fn item_count(sim: &SimState, item_id: u32) -> u32 {
    sim.bag_items
        .iter()
        .filter(|((bag, _), slot)| slot.item_id == item_id && is_carried_container(*bag))
        .map(|(_, slot)| slot.stack_count.max(0) as u32)
        .sum()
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

/// What one crafting request changed.
#[derive(Default)]
pub struct Crafted {
    pub count: u32,
    pub bags: BTreeSet<i32>,
    pub ranks_gained: u32,
    /// The bags had no room for the next product.
    pub is_out_of_room: bool,
}

/// Craft up to `count` times while reagents and bag space last.
///
/// An orange recipe raises the skill rank; other colors do not. No target item
/// is modeled for enchantments: they only use their reagents.
pub fn craft(sim: &mut SimState, recipe: &Recipe, count: u32) -> Crafted {
    let mut crafted = Crafted::default();
    while crafted.count < count && available(sim, recipe) > 0 {
        let Some(product) = plan_product(sim, recipe) else {
            crafted.is_out_of_room = true;
            break;
        };
        craft_once(sim, recipe, product, &mut crafted);
    }
    crafted
}

/// The slots for the product of one craft. An enchantment makes no item.
fn plan_product(sim: &SimState, recipe: &Recipe) -> Option<Placement> {
    let made = if recipe.item == 0 {
        0
    } else {
        recipe.min_made.max(1) as i32
    };
    plan_placement(sim, CARRIED_BAG_IDS, recipe.item, made)
}

fn craft_once(sim: &mut SimState, recipe: &Recipe, product: Placement, crafted: &mut Crafted) {
    let skill_line = recipe.skill_line as i32;
    let LineRank { current, maximum } = line_rank(&sim.crafting, skill_line);
    for &(item, needed) in &recipe.reagents {
        let stacks = sim.bag_items.iter_mut();
        let carried = stacks.filter(|((bag, _), _)| is_carried_container(*bag));
        consume_item_stacks(carried, item, needed as i32, &mut crafted.bags);
    }
    sim.bag_items.retain(|_, item| item.stack_count > 0);
    let slots = product.store(sim);
    crafted.bags.extend(slots.into_iter().map(|(bag, _)| bag));
    if current < maximum && difficulty(recipe, current as u32) == "optimal" {
        let current = current + 1;
        let raised = LineRank { current, maximum };
        sim.crafting.skill_ranks.insert(skill_line, raised);
        crafted.ranks_gained += 1;
    }
    crafted.count += 1;
}
