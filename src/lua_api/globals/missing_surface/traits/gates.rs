//! The gates of a talent tree (clean room answer 502, G1 to G3).
use super::conditions::IS_GATE;
use super::{TRAIT_COND_DB, TRAIT_NODE_DB, is_node_visible, spec_id_for_config_query};
use crate::lua_api::SimState;
use crate::traits::{TraitNodeInfo, TraitTreeInfo};

/// Nodes with a smaller difference of their Y positions are in the same row.
const ROW_TOLERANCE: u32 = 20;

pub(super) struct Gate {
    pub(super) top_left: &'static TraitNodeInfo,
    pub(super) condition: u32,
}

/// Each gate condition of the groups with its first node. A config that does not exist hides no
/// node.
pub(super) fn gates_of_tree(sim: &SimState, config: i32, tree: &TraitTreeInfo) -> Vec<Gate> {
    let spec = spec_id_for_config_query(config, sim);
    let nodes = tree.node_ids.iter().filter_map(|id| TRAIT_NODE_DB.get(id));
    let mut gates = Vec::new();
    for node in nodes.filter(|node| spec.is_none() || is_node_visible(node, spec)) {
        for &condition in node.group_cond_ids.iter().filter(|id| is_gate(id)) {
            keep_first_node(&mut gates, node, condition);
        }
    }
    in_order(gates)
}

fn is_gate(condition: &u32) -> bool {
    TRAIT_COND_DB
        .get(condition)
        .is_some_and(|cond| cond.flags & IS_GATE != 0)
}

fn keep_first_node(gates: &mut Vec<Gate>, node: &'static TraitNodeInfo, condition: u32) {
    match gates.iter_mut().find(|gate| gate.condition == condition) {
        Some(gate) if comes_before(node, gate.top_left) => gate.top_left = node,
        Some(_) => {}
        None => gates.push(Gate {
            top_left: node,
            condition,
        }),
    }
}

/// The comparison is not a total order, and `sort_by` can panic with such a comparison. So this
/// inserts each gate before the first one that it precedes.
fn in_order(gates: Vec<Gate>) -> Vec<Gate> {
    let mut ordered: Vec<Gate> = Vec::with_capacity(gates.len());
    for gate in gates {
        let place = ordered
            .iter()
            .position(|other| comes_before(gate.top_left, other.top_left))
            .unwrap_or(ordered.len());
        ordered.insert(place, gate);
    }
    ordered
}

pub(super) fn comes_before(node: &TraitNodeInfo, other: &TraitNodeInfo) -> bool {
    if node.pos_y.abs_diff(other.pos_y) >= ROW_TOLERANCE {
        node.pos_y < other.pos_y
    } else {
        (node.pos_x, node.id) < (other.pos_x, other.id)
    }
}
