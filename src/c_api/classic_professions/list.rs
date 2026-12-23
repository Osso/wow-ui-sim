//! The rows of a profession window: headers, then the recipes under them.

use super::catalog::{self, Recipe};
use super::{Window, available};
use crate::lua_api::state::SimState;
use std::collections::BTreeMap;

pub enum Row {
    Header { name: String, expanded: bool },
    Recipe(&'static Recipe),
}

/// `rows[..shown]` is the visible list. Recipes that a filter or a collapsed
/// header hides follow, so that the selection keeps an index.
pub struct List {
    pub rows: Vec<Row>,
    pub shown: usize,
}

impl List {
    pub fn row(&self, index: i32) -> Option<&Row> {
        self.rows.get(usize::try_from(index).ok()?.checked_sub(1)?)
    }

    pub fn recipe(&self, index: i32) -> Option<&'static Recipe> {
        match self.row(index)? {
            Row::Recipe(recipe) => Some(recipe),
            Row::Header { .. } => None,
        }
    }

    /// One-based index of the first visible recipe, or zero.
    pub fn first_recipe(&self) -> usize {
        self.rows[..self.shown]
            .iter()
            .position(|row| matches!(row, Row::Recipe(_)))
            .map_or(0, |position| position + 1)
    }

    /// One-based index of a recipe, or zero.
    pub fn index_of(&self, spell: Option<u32>) -> usize {
        self.rows
            .iter()
            .position(|row| matches!(row, Row::Recipe(recipe) if Some(recipe.spell) == spell))
            .map_or(0, |position| position + 1)
    }
}

/// Item subclass of the product; enchantments group by the text before ` - `.
pub fn header_name(recipe: &Recipe) -> &'static str {
    if let Some(item) = catalog::item(recipe.item) {
        return item.subclass;
    }
    match recipe.name.split_once(" - ") {
        Some((group, _)) => group,
        None => catalog::profession_name(recipe.skill_line).unwrap_or_default(),
    }
}

/// Equipment slot of the product; `None` for items that are not worn.
pub fn slot_name(recipe: &Recipe) -> Option<&'static str> {
    Some(match catalog::item(recipe.item)?.inventory_type {
        1 => "Head",
        3 => "Shoulder",
        5 | 20 => "Chest",
        6 => "Waist",
        7 => "Legs",
        8 => "Feet",
        9 => "Wrist",
        10 => "Hands",
        13 => "One-Hand",
        14 => "Off Hand",
        17 => "Two-Hand",
        26 => "Ranged",
        _ => return None,
    })
}

fn sorted_names(names: impl Iterator<Item = &'static str>) -> Vec<&'static str> {
    let mut names: Vec<_> = names.collect();
    names.sort_unstable();
    names.dedup();
    names
}

pub fn subclass_names(skill_line: u32) -> Vec<&'static str> {
    sorted_names(catalog::recipes(skill_line).map(header_name))
}

pub fn slot_names(skill_line: u32) -> Vec<&'static str> {
    sorted_names(catalog::recipes(skill_line).filter_map(slot_name))
}

fn selected<'a>(names: &[&'a str], index: usize) -> Option<&'a str> {
    index.checked_sub(1).and_then(|i| names.get(i)).copied()
}

/// Inventory type global of the item an enchantment goes on.
pub fn enchant_slot(recipe: &Recipe) -> Option<&'static str> {
    Some(
        match recipe.name.strip_prefix("Enchant ")?.split_once(" - ")?.0 {
            "Bracer" => "INVTYPE_WRIST",
            "Chest" => "INVTYPE_CHEST",
            "Cloak" => "INVTYPE_CLOAK",
            "Boots" => "INVTYPE_FEET",
            "Gloves" => "INVTYPE_HAND",
            "Shield" => "INVTYPE_SHIELD",
            "Weapon" => "INVTYPE_WEAPON",
            "2H Weapon" => "INVTYPE_2HWEAPON",
            _ => return None,
        },
    )
}

pub fn enchant_slots(skill_line: u32) -> Vec<&'static str> {
    sorted_names(catalog::recipes(skill_line).filter_map(enchant_slot))
}

/// Filters that both windows share.
fn matches(sim: &SimState, window: &Window, recipe: &Recipe) -> bool {
    let level = catalog::item(recipe.item).map_or(0, |item| item.item_level);
    let name = window.name_filter.to_lowercase();
    recipe.name.to_lowercase().contains(&name)
        && (window.levels == (0, 0) || (window.levels.0..=window.levels.1).contains(&level))
        && (!window.makeable_only || available(sim, recipe) > 0)
}

/// Recipes under one header each, orange first.
fn groups(
    sim: &SimState,
    window: &Window,
    skill_line: u32,
) -> BTreeMap<&'static str, Vec<&'static Recipe>> {
    let mut groups: BTreeMap<_, Vec<_>> = BTreeMap::new();
    let subclasses = subclass_names(skill_line);
    let slots = slot_names(skill_line);
    let recipes = catalog::recipes(skill_line).filter(|recipe| {
        selected(&subclasses, window.subclass).is_none_or(|wanted| header_name(recipe) == wanted)
            && selected(&slots, window.slot).is_none_or(|wanted| slot_name(recipe) == Some(wanted))
            && matches(sim, window, recipe)
    });
    for recipe in recipes {
        groups.entry(header_name(recipe)).or_default().push(recipe);
    }
    for recipes in groups.values_mut() {
        recipes.sort_by_key(|recipe| (std::cmp::Reverse(recipe.yellow), recipe.name));
    }
    groups
}

/// Trade skill rows with headers.
pub fn with_headers(sim: &SimState, window: &Window, skill_line: u32) -> List {
    let mut rows = Vec::new();
    for (name, recipes) in groups(sim, window, skill_line) {
        let expanded = !window.collapsed.contains(name);
        rows.push(Row::Header {
            name: name.to_string(),
            expanded,
        });
        if expanded {
            rows.extend(recipes.into_iter().map(Row::Recipe));
        }
    }
    append_hidden(rows, skill_line)
}

/// Craft rows: one list without headers, orange first.
pub fn flat(sim: &SimState, window: &Window, skill_line: u32) -> List {
    let slots = enchant_slots(skill_line);
    let mut recipes: Vec<_> = catalog::recipes(skill_line)
        .filter(|recipe| {
            selected(&slots, window.slot).is_none_or(|wanted| enchant_slot(recipe) == Some(wanted))
                && matches(sim, window, recipe)
        })
        .collect();
    recipes.sort_by_key(|recipe| (std::cmp::Reverse(recipe.yellow), recipe.name));
    append_hidden(recipes.into_iter().map(Row::Recipe).collect(), skill_line)
}

fn append_hidden(mut rows: Vec<Row>, skill_line: u32) -> List {
    let shown = rows.len();
    let hidden: Vec<_> = catalog::recipes(skill_line)
        .filter(|recipe| {
            !rows
                .iter()
                .any(|row| matches!(row, Row::Recipe(other) if other.spell == recipe.spell))
        })
        .collect();
    rows.extend(hidden.into_iter().map(Row::Recipe));
    List { rows, shown }
}
