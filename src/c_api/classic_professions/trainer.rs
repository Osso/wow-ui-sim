//! The trainer window, and the profession trainer: it teaches the recipes that the character does not
//! know. Trainer lists, skill requirements and prices are server data; the
//! selection, `yellow - 30` requirement and price are simulator choices.

use super::catalog::{self, Recipe};
use super::list::{self, List, Row};
use crate::lua_api::state::SimState;
use std::collections::{BTreeMap, BTreeSet};

/// A trainer requires this much less skill than the yellow rank of a recipe.
const REQUIREMENT_BELOW_YELLOW: u32 = 30;
/// Copper for each required skill point.
const COPPER_PER_RANK: u32 = 10;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Teaches {
    Profession(u32),
    Class,
}

#[derive(Debug, Default)]
pub struct TrainerWindow {
    /// What the open trainer teaches.
    pub teaches: Option<Teaches>,
    pub selected: Option<u32>,
    pub collapsed: BTreeSet<String>,
}

/// Visibility of the service types: available, unavailable, used.
pub type Filters = [bool; 3];

/// Era and Anniversary filters; used services start hidden, as the frame sets.
#[cfg(not(feature = "client-wrath"))]
#[derive(Debug)]
pub struct ShownTypes(pub Filters);

#[cfg(not(feature = "client-wrath"))]
impl Default for ShownTypes {
    fn default() -> Self {
        Self([true, true, false])
    }
}

pub fn required_rank(recipe: &Recipe) -> u32 {
    recipe
        .yellow
        .saturating_sub(REQUIREMENT_BELOW_YELLOW)
        .max(1)
}

pub fn cost(recipe: &Recipe) -> u32 {
    required_rank(recipe) * COPPER_PER_RANK
}

pub fn service_type(sim: &SimState, recipe: &Recipe) -> &'static str {
    let professions = &sim.classic_professions;
    if professions.learned.contains(&recipe.spell) {
        "used"
    } else if professions.rank(recipe.skill_line) >= required_rank(recipe) {
        "available"
    } else {
        "unavailable"
    }
}

pub fn shows(filters: Filters, service_type: &str) -> bool {
    match service_type {
        "available" => filters[0],
        "unavailable" => filters[1],
        _ => filters[2],
    }
}

fn services(skill_line: u32) -> impl Iterator<Item = &'static Recipe> {
    catalog::recipes(skill_line).filter(|recipe| recipe.from_trainer)
}

/// Services under item subclass headers, lowest requirement first. Hidden
/// services follow the visible rows, so that the selection keeps an index.
pub fn services_list(sim: &SimState, skill_line: u32, filters: Filters) -> List {
    let mut groups: BTreeMap<_, Vec<_>> = BTreeMap::new();
    for recipe in services(skill_line) {
        if shows(filters, service_type(sim, recipe)) {
            groups
                .entry(list::header_name(recipe))
                .or_default()
                .push(recipe);
        }
    }
    let mut rows = Vec::new();
    for (name, mut recipes) in groups {
        let expanded = !sim.classic_professions.trainer.collapsed.contains(name);
        rows.push(Row::Header {
            name: name.to_string(),
            expanded,
        });
        if expanded {
            recipes.sort_by_key(|recipe| (required_rank(recipe), recipe.name));
            rows.extend(recipes.into_iter().map(Row::Recipe));
        }
    }
    list::append_hidden(rows, services(skill_line))
}

/// The first available recipe, to select when the trainer opens.
pub fn first_available(sim: &SimState, skill_line: u32) -> Option<u32> {
    services(skill_line)
        .filter(|recipe| service_type(sim, recipe) == "available")
        .min_by_key(|recipe| (required_rank(recipe), recipe.name))
        .map(|recipe| recipe.spell)
}

/// Open a trainer with one service selected.
pub fn open(sim: &mut SimState, teaches: Teaches, selected: Option<u32>) {
    sim.classic_professions.trainer = TrainerWindow {
        teaches: Some(teaches),
        selected,
        collapsed: BTreeSet::new(),
    };
}

/// Pay for an available service and learn its recipe.
pub fn learn(sim: &mut SimState, recipe: &Recipe) -> bool {
    let price = i64::from(cost(recipe));
    if service_type(sim, recipe) != "available" || sim.player.money < price {
        return false;
    }
    sim.player.money -= price;
    sim.classic_professions.learned.insert(recipe.spell);
    true
}
