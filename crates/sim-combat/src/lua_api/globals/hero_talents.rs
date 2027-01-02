//! Minimal hero talent helpers used by the current talent-state bootstrap.

use crate::traits::TRAIT_ENTRY_DB;
use crate::traits::TRAIT_NODE_DB;
#[cfg(modern_retail_api)]
pub(crate) use sim_base::lua_api::globals::hero_talents::class_tree_for_class;
pub(crate) use sim_base::lua_api::globals::hero_talents::class_tree_for_spec;
#[cfg(modern_retail_api)]
use sim_base::lua_api::globals::hero_talents::hero_selection_node;
pub(crate) use sim_base::lua_api::globals::hero_talents::hero_tree_currency;
#[cfg(modern_retail_api)]
use sim_base::lua_api::globals::hero_talents::hero_tree_entries;
#[cfg(modern_retail_api)]
pub(crate) use sim_base::lua_api::globals::hero_talents::is_hero_currency;
pub(crate) use sim_base::lua_api::globals::hero_talents::node_price;
pub(crate) use sim_base::lua_api::globals::hero_talents::points_at_level;
#[cfg(modern_retail_api)]
use sim_base::lua_api::globals::hero_talents::visible_conditions;
use std::collections::HashSet;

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
