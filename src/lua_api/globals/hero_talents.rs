//! Minimal hero talent helpers used by the current talent-state bootstrap.

use crate::lua_api::SimState;
use crate::traits::{
    TRAIT_COND_DB, TRAIT_ENTRY_DB, TRAIT_NODE_DB, TRAIT_TREE_DB, TraitCondInfo, TraitNodeInfo,
};
use sim_data::class_talent_trees::{
    CAMELOT_CLASS_TREES, CLASS_TREES, HERO_TREE_CURRENCIES, NODE_PRICES, SPEC_SETS,
};
use std::collections::{HashMap, HashSet};

pub(crate) fn spec_id_to_spec_set(spec_id: u32) -> u32 {
    value_for_key(SPEC_SETS, spec_id).unwrap_or(0)
}

pub(crate) fn class_tree_for_spec(spec_id: u32) -> Option<u32> {
    class_tree_for_class(crate::specializations::spec_by_id(spec_id)?.class_id)
}

pub(crate) fn class_tree_for_class(class_id: u32) -> Option<u32> {
    let trees = if cfg!(feature = "client-wowforever") {
        CAMELOT_CLASS_TREES
    } else {
        CLASS_TREES
    };
    value_for_key(trees, class_id)
}

/// The cost of one rank of a node.
pub(crate) fn node_price(node: u32) -> u32 {
    value_for_key(NODE_PRICES, node).unwrap_or(1)
}

pub(crate) fn hero_tree_currency(sub_tree_id: u32) -> Option<u32> {
    value_for_key(HERO_TREE_CURRENCIES, sub_tree_id)
}

fn value_for_key(rows: &[(u32, u32)], key: u32) -> Option<u32> {
    let index = rows.binary_search_by_key(&key, |row| row.0).ok()?;
    Some(rows[index].1)
}

/// The node of the class tree in which this specialization selects its hero tree.
fn hero_selection_node(spec_id: u32) -> Option<&'static TraitNodeInfo> {
    let tree = TRAIT_TREE_DB.get(&class_tree_for_spec(spec_id)?)?;
    let spec_set = value_for_key(SPEC_SETS, spec_id)?;
    let nodes = tree.node_ids.iter().filter_map(|id| TRAIT_NODE_DB.get(id));
    nodes
        .filter(|node| node.node_type == 3)
        .find(|node| node_is_for_spec_set(node, spec_set))
}

fn node_is_for_spec_set(node: &TraitNodeInfo, spec_set: u32) -> bool {
    visible_conditions(node).any(|cond| cond.spec_set_id == spec_set)
}

/// The `Visible` conditions of the node, then those of its groups.
fn visible_conditions(node: &TraitNodeInfo) -> impl Iterator<Item = &'static TraitCondInfo> {
    let conditions = node.cond_ids.iter().chain(node.group_cond_ids);
    conditions
        .filter_map(|id| TRAIT_COND_DB.get(id))
        .filter(|cond| cond.cond_type == 1)
}

/// The entries of a selection node with their hero trees.
fn hero_tree_entries(node: &TraitNodeInfo) -> impl Iterator<Item = (u32, u32)> {
    let entries = node
        .entry_ids
        .iter()
        .filter_map(|id| TRAIT_ENTRY_DB.get(id));
    entries
        .filter(|entry| entry.sub_tree_id != 0)
        .map(|entry| (entry.id, entry.sub_tree_id))
}

/// The hero trees that this specialization can select, in the order of the entries, and the level
/// that unlocks them: the last condition of the selection node with a level gives it.
#[cfg(modern_retail_api)]
pub(crate) fn hero_trees_for_spec(spec_id: u32) -> Option<(Vec<u32>, u32)> {
    let node = hero_selection_node(spec_id)?;
    let levels = visible_conditions(node).map(|cond| cond.required_level);
    let level = levels.filter(|&level| level != 0).last()?;
    Some((
        hero_tree_entries(node).map(|(_, tree)| tree).collect(),
        level,
    ))
}

pub fn auto_select_hero_spec_for_spec(
    active_spec_id: u32,
    node_ranks: &mut HashMap<u32, u32>,
    node_selections: &mut HashMap<u32, u32>,
) {
    let Some(node) = hero_selection_node(active_spec_id) else {
        return;
    };
    if let Some((entry_id, _)) = hero_tree_entries(node).next() {
        node_selections.insert(node.id, entry_id);
        node_ranks.insert(node.id, 1);
    }
}

pub fn selection_node_ids_for_subtree(sub_tree_id: u32) -> Vec<u32> {
    let mut node_ids = Vec::new();
    let mut seen_node_ids = HashSet::new();
    for node in TRAIT_NODE_DB.values() {
        if node.node_type != 3 {
            continue;
        }
        for &entry_id in node.entry_ids {
            let Some(entry) = TRAIT_ENTRY_DB.get(&entry_id) else {
                continue;
            };
            if entry.sub_tree_id == sub_tree_id && seen_node_ids.insert(node.id) {
                node_ids.push(node.id);
            }
        }
    }
    node_ids.sort_unstable();
    node_ids
}

pub fn subtree_position(sub_tree_id: u32) -> (i32, i32) {
    let mut sum_x = 0_i64;
    let mut min_y = i32::MAX;
    let mut count = 0_u32;

    for node in TRAIT_NODE_DB.values() {
        if node.sub_tree_id != sub_tree_id || node.node_type == 3 {
            continue;
        }
        sum_x += node.pos_x as i64;
        min_y = min_y.min(node.pos_y);
        count += 1;
    }

    if count == 0 {
        (0, 0)
    } else {
        ((sum_x / count as i64) as i32, min_y)
    }
}

#[cfg(modern_retail_api)]
pub fn get_active_hero_subtree(state: &SimState) -> Option<u32> {
    let active_spec_id = crate::specializations::specs_for_class(state.player.class_index as u32)
        .nth((state.player.active_spec_index - 1).max(0) as usize)
        .map(|spec| spec.id)
        .unwrap_or(66);
    let node = hero_selection_node(active_spec_id)?;
    let selected = state.talents.node_selections.get(&node.id)?;
    hero_tree_entries(node)
        .find(|(entry_id, _)| entry_id == selected)
        .map(|(_, tree)| tree)
}
