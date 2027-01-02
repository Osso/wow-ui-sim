//! Minimal hero talent helpers used by the current talent-state bootstrap.

use crate::traits::{
    TRAIT_COND_DB, TRAIT_ENTRY_DB, TRAIT_NODE_DB, TRAIT_TREE_DB, TraitCondInfo, TraitNodeInfo,
};
use sim_data::class_talent_trees::{
    CAMELOT_CLASS_TREES, CLASS_TREES, HERO_TREE_CURRENCIES, LEVEL_POINTS, NODE_PRICES, SPEC_SETS,
};
use std::collections::HashMap;

pub(crate) fn spec_id_to_spec_set(spec_id: u32) -> u32 {
    value_for_key(SPEC_SETS, spec_id).unwrap_or(0)
}

pub fn class_tree_for_spec(spec_id: u32) -> Option<u32> {
    class_tree_for_class(crate::specializations::spec_by_id(spec_id)?.class_id)
}

pub fn class_tree_for_class(class_id: u32) -> Option<u32> {
    let trees = if cfg!(feature = "client-wowforever") {
        CAMELOT_CLASS_TREES
    } else {
        CLASS_TREES
    };
    value_for_key(trees, class_id)
}

/// The cost of one rank of a node.
pub fn node_price(node: u32) -> u32 {
    value_for_key(NODE_PRICES, node).map_or(1, |(_, price)| price)
}

/// The currency of a node whose rank does not cost 1.
pub fn priced_node_currency(node: u32) -> Option<u32> {
    value_for_key(NODE_PRICES, node).map(|(currency, _)| currency)
}

pub fn hero_tree_currency(sub_tree_id: u32) -> Option<u32> {
    value_for_key(HERO_TREE_CURRENCIES, sub_tree_id)
}

pub fn is_hero_currency(currency: u32) -> bool {
    HERO_TREE_CURRENCIES.iter().any(|row| row.1 == currency)
}

/// The talent points of a level. `None` for a currency that the levels do not give.
pub fn points_at_level(currency: u32, level: i32) -> Option<u32> {
    let first = LEVEL_POINTS.partition_point(|row| row.0 < currency);
    let rows = LEVEL_POINTS[first..]
        .iter()
        .take_while(|row| row.0 == currency);
    let levels: Vec<_> = rows.map(|row| row.1).collect();
    let is_reached = |&at: &u32| i32::try_from(at).is_ok_and(|at| at <= level);
    (!levels.is_empty()).then(|| levels.partition_point(is_reached) as u32)
}

fn value_for_key<V: Copy>(rows: &[(u32, V)], key: u32) -> Option<V> {
    let index = rows.binary_search_by_key(&key, |row| row.0).ok()?;
    Some(rows[index].1)
}

/// The node of the class tree in which this specialization selects its hero tree.
pub fn hero_selection_node(spec_id: u32) -> Option<&'static TraitNodeInfo> {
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
pub fn visible_conditions(node: &TraitNodeInfo) -> impl Iterator<Item = &'static TraitCondInfo> {
    let conditions = node.cond_ids.iter().chain(node.group_cond_ids);
    conditions
        .filter_map(|id| TRAIT_COND_DB.get(id))
        .filter(|cond| cond.cond_type == 1)
}

/// The entries of a selection node with their hero trees.
pub fn hero_tree_entries(node: &TraitNodeInfo) -> impl Iterator<Item = (u32, u32)> {
    let entries = node
        .entry_ids
        .iter()
        .filter_map(|id| TRAIT_ENTRY_DB.get(id));
    entries
        .filter(|entry| entry.sub_tree_id != 0)
        .map(|entry| (entry.id, entry.sub_tree_id))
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
