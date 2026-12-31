//! The rows of a profession window: headers, then the recipes under them.

use super::catalog::{self, Recipe};
use super::{ClassicProfessionState, EntryMask, Window, available};
use crate::lua_api::globals::profession_data;
use crate::lua_api::state::SimState;
use std::collections::BTreeMap;

pub enum Row<T = &'static Recipe> {
    Header { name: String, expanded: bool },
    Recipe(T),
}

/// `rows[..shown]` is the visible list. Recipes that a filter or a collapsed
/// header hides follow, so that the selection keeps an index.
pub struct List<T = &'static Recipe> {
    pub rows: Vec<Row<T>>,
    pub shown: usize,
}

impl<T: Copy> List<T> {
    pub fn row(&self, index: i32) -> Option<&Row<T>> {
        self.rows.get(usize::try_from(index).ok()?.checked_sub(1)?)
    }

    pub fn recipe(&self, index: i32) -> Option<T> {
        match self.row(index)? {
            Row::Recipe(recipe) => Some(*recipe),
            Row::Header { .. } => None,
        }
    }

    /// Names of the header at `index`, or of every header for index zero.
    pub fn header_names(&self, index: i32) -> Vec<String> {
        self.rows
            .iter()
            .enumerate()
            .filter(|(position, _)| index == 0 || *position as i32 + 1 == index)
            .filter_map(|(_, row)| match row {
                Row::Header { name, .. } => Some(name.clone()),
                Row::Recipe(_) => None,
            })
            .collect()
    }

    /// One-based index of the first visible recipe, or zero.
    pub fn first_recipe(&self) -> usize {
        self.rows[..self.shown]
            .iter()
            .position(|row| matches!(row, Row::Recipe(_)))
            .map_or(0, |position| position + 1)
    }

    /// One-based index of the first matching entry, or zero.
    pub fn position_of(&self, wanted: impl Fn(T) -> bool) -> usize {
        self.rows
            .iter()
            .position(|row| matches!(row, Row::Recipe(entry) if wanted(*entry)))
            .map_or(0, |position| position + 1)
    }

    /// The same rows with each entry converted.
    pub fn map<U>(self, convert: impl Fn(T) -> U) -> List<U> {
        let rows = self.rows.into_iter().map(|row| match row {
            Row::Header { name, expanded } => Row::Header { name, expanded },
            Row::Recipe(entry) => Row::Recipe(convert(entry)),
        });
        List {
            rows: rows.collect(),
            shown: self.shown,
        }
    }
}

impl List {
    /// One-based index of a recipe, or zero.
    pub fn index_of(&self, spell: Option<u32>) -> usize {
        self.position_of(|recipe| Some(recipe.spell) == spell)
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

/// Order key and name of the header of a trade skill. Mists groups by `TradeSkillCategory`
/// (VERIFIED, clean room request 635); the other clients have no such table.
fn trade_group(recipe: &Recipe) -> (i32, &'static str) {
    match profession_data::get_category(recipe.category as i32) {
        Some(category) => (category.ui_order, category.name),
        None => (0, header_name(recipe)),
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

fn sorted<T: Ord>(entries: impl Iterator<Item = T>) -> Vec<T> {
    let mut entries: Vec<_> = entries.collect();
    entries.sort_unstable();
    entries.dedup();
    entries
}

pub fn subclass_names(state: &ClassicProfessionState, skill_line: u32) -> Vec<&'static str> {
    let groups = sorted(state.known_recipes(skill_line).map(trade_group));
    groups.into_iter().map(|(_, name)| name).collect()
}

pub fn slot_names(state: &ClassicProfessionState, skill_line: u32) -> Vec<&'static str> {
    sorted(state.known_recipes(skill_line).filter_map(slot_name))
}

/// Whether the entry of `name` is on. A recipe without an entry shows only without a filter.
fn passes(mask: EntryMask, names: &[&str], name: Option<&str>) -> bool {
    let position = names.iter().position(|entry| Some(*entry) == name);
    mask.is_all() || position.is_some_and(|position| mask.is_chosen(position + 1))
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

pub fn enchant_slots(state: &ClassicProfessionState, skill_line: u32) -> Vec<&'static str> {
    sorted(state.known_recipes(skill_line).filter_map(enchant_slot))
}

/// The search text is in the recipe or its product; reagents do not count.
fn has_text(recipe: &Recipe, text: &str) -> bool {
    let text = text.to_lowercase();
    let product = catalog::item(recipe.item).map_or("", |item| item.name);
    let texts = [recipe.name, product, recipe.description];
    texts.iter().any(|own| own.to_lowercase().contains(&text))
}

/// The item level of the product is in the bounds; zero is no bound.
fn has_level(recipe: &Recipe, (min, max): (u32, u32)) -> bool {
    let level = catalog::item(recipe.item).map_or(0, |item| item.item_level);
    level >= min && (max == 0 || level <= max)
}

/// Filters that both windows share.
fn matches(sim: &SimState, window: &Window, recipe: &Recipe) -> bool {
    has_text(recipe, &window.name_filter)
        && has_level(recipe, window.levels)
        && (!window.makeable_only || available(sim, recipe) > 0)
        && (!window.skill_ups_only || super::rank(sim, recipe.skill_line) < recipe.grey)
}

/// Recipes under one header each, orange first.
fn groups(
    sim: &SimState,
    window: &Window,
    skill_line: u32,
) -> BTreeMap<(i32, &'static str), Vec<&'static Recipe>> {
    let mut groups: BTreeMap<_, Vec<_>> = BTreeMap::new();
    let professions = &sim.classic_professions;
    let subclasses = subclass_names(professions, skill_line);
    let slots = slot_names(professions, skill_line);
    let recipes = professions.known_recipes(skill_line).filter(|recipe| {
        passes(window.subclasses, &subclasses, Some(trade_group(recipe).1))
            && passes(window.slots, &slots, slot_name(recipe))
            && matches(sim, window, recipe)
    });
    for recipe in recipes {
        groups.entry(trade_group(recipe)).or_default().push(recipe);
    }
    for recipes in groups.values_mut() {
        recipes.sort_by_key(|recipe| (std::cmp::Reverse(recipe.yellow), recipe.name));
    }
    groups
}

/// Trade skill rows with headers.
pub fn with_headers(sim: &SimState, window: &Window, skill_line: u32) -> List {
    let mut rows = Vec::new();
    for ((_, name), recipes) in groups(sim, window, skill_line) {
        let expanded = !window.collapsed.contains(name);
        rows.push(Row::Header {
            name: name.to_string(),
            expanded,
        });
        if expanded {
            rows.extend(recipes.into_iter().map(Row::Recipe));
        }
    }
    append_hidden(rows, sim.classic_professions.known_recipes(skill_line))
}

/// Craft rows: one list without headers, orange first.
pub fn flat(sim: &SimState, window: &Window, skill_line: u32) -> List {
    let professions = &sim.classic_professions;
    let slots = enchant_slots(professions, skill_line);
    let mut recipes: Vec<_> = professions
        .known_recipes(skill_line)
        .filter(|recipe| {
            passes(window.slots, &slots, enchant_slot(recipe)) && matches(sim, window, recipe)
        })
        .collect();
    recipes.sort_by_key(|recipe| (std::cmp::Reverse(recipe.yellow), recipe.name));
    let rows = recipes.into_iter().map(Row::Recipe).collect();
    append_hidden(rows, professions.known_recipes(skill_line))
}

/// Put the recipes of `all` that have no visible row after the visible rows.
pub(super) fn append_hidden(
    mut rows: Vec<Row>,
    all: impl Iterator<Item = &'static Recipe>,
) -> List {
    let shown = rows.len();
    let hidden: Vec<_> = all
        .filter(|recipe| {
            !rows
                .iter()
                .any(|row| matches!(row, Row::Recipe(other) if other.spell == recipe.spell))
        })
        .collect();
    rows.extend(hidden.into_iter().map(Row::Recipe));
    List { rows, shown }
}
