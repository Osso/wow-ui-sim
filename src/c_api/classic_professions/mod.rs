//! Professions of the Vanilla, TBC and Wrath trade skill and craft windows.
//!
//! See `docs/specs/classic-professions.md`.

pub mod catalog;
pub mod list;
pub mod trainer;

use crate::c_api::crafting_execution::{add_output_item, consume_item_stacks, free_bag0_slot};
use crate::c_api::item_count::is_carried_container;
use crate::lua_api::state::SimState;
use catalog::Recipe;
use std::collections::{BTreeSet, HashMap};

pub const BLACKSMITHING: u32 = 164;
pub const ENCHANTING: u32 = 333;
/// The character is a journeyman of both professions.
const START_RANK: u32 = 80;
const MAX_RANK: u32 = 150;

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
    ranks: HashMap<u32, u32>,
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
    pub fn rank(&self, skill_line: u32) -> u32 {
        self.ranks.get(&skill_line).copied().unwrap_or(START_RANK)
    }

    pub fn max_rank(&self) -> u32 {
        MAX_RANK
    }

    pub fn knows(&self, recipe: &Recipe) -> bool {
        !recipe.from_trainer || self.learned.contains(&recipe.spell)
    }

    pub fn known_recipes(&self, skill_line: u32) -> impl Iterator<Item = &'static Recipe> {
        catalog::recipes(skill_line).filter(|recipe| self.knows(recipe))
    }
}

/// Orange, yellow, green or grey at the given skill rank.
pub fn difficulty(recipe: &Recipe, rank: u32) -> &'static str {
    if rank >= recipe.grey {
        "trivial"
    } else if rank >= (recipe.yellow + recipe.grey) / 2 {
        "easy"
    } else if rank >= recipe.yellow {
        "medium"
    } else {
        "optimal"
    }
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
}

/// Craft up to `count` times while reagents and bag space last.
///
/// An orange recipe raises the skill rank; other colors do not. No target item
/// is modeled for enchantments: they only use their reagents.
pub fn craft(sim: &mut SimState, recipe: &Recipe, count: u32) -> Crafted {
    let mut crafted = Crafted::default();
    while crafted.count < count && available(sim, recipe) > 0 && has_room(sim, recipe) {
        craft_once(sim, recipe, &mut crafted);
    }
    crafted
}

fn has_room(sim: &SimState, recipe: &Recipe) -> bool {
    recipe.item == 0 || item_count(sim, recipe.item) > 0 || free_bag0_slot(sim).is_some()
}

fn craft_once(sim: &mut SimState, recipe: &Recipe, crafted: &mut Crafted) {
    let rank = sim.classic_professions.rank(recipe.skill_line);
    let capacity = sim.inventory().bag_num_slots(0);
    for &(item, needed) in &recipe.reagents {
        let stacks = sim.bag_items.iter_mut();
        let carried = stacks.filter(|((bag, _), _)| is_carried_container(*bag));
        consume_item_stacks(carried, item, needed as i32, &mut crafted.bags);
    }
    sim.bag_items.retain(|_, item| item.stack_count > 0);
    if recipe.item != 0 {
        let made = recipe.min_made.max(1) as i32;
        let bags = &mut sim.bag_items;
        let slot = add_output_item(bags, capacity, recipe.item, made, is_carried_container);
        sim.new_bag_items.insert(slot);
        crafted.bags.insert(slot.0);
    }
    if rank < MAX_RANK && difficulty(recipe, rank) == "optimal" {
        sim.classic_professions
            .ranks
            .insert(recipe.skill_line, rank + 1);
        crafted.ranks_gained += 1;
    }
    crafted.count += 1;
}
