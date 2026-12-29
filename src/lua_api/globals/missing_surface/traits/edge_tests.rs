//! Edge rules that no node of our trait rows shows: flag 16 and the edge types 3 and 4.
//! Native evidence: clean room answer 451, parts 2 and 5.

use super::conditions::Character;
use super::{ConfigRanks, edge_requirements_met};
use crate::lua_api::SimState;
use crate::traits::TraitNodeInfo;
use std::collections::HashMap;

const NODE: u32 = 1;
/// A stock entry with two ranks.
const TWO_RANK_ENTRY: &[u32] = if cfg!(feature = "client-wowforever") {
    &[136483]
} else {
    &[128295]
};

fn start_node(node_type: u32, flags: u32) -> TraitNodeInfo {
    TraitNodeInfo {
        id: NODE,
        tree_id: 0,
        pos_x: 0,
        pos_y: 0,
        node_type,
        flags,
        sub_tree_id: 0,
        entry_ids: TWO_RANK_ENTRY,
        cond_ids: &[],
        edges: &[],
        group_ids: &[],
        group_cond_ids: &[],
    }
}

fn is_active(edge_type: u32, start: &TraitNodeInfo, rank: u32) -> bool {
    let ranks = HashMap::from([(NODE, rank)]);
    let selections = HashMap::new();
    let sim = SimState::default();
    let config = ConfigRanks {
        ranks: &ranks,
        selections: &selections,
        character: Character {
            sim: &sim,
            spec: None,
        },
    };
    config.is_edge_active(edge_type, start)
}

#[test]
fn an_edge_needs_all_ranks_of_its_start_node() {
    let start = start_node(0, 0);
    for edge_type in [2, 3] {
        assert!(!is_active(edge_type, &start, 1));
        assert!(is_active(edge_type, &start, 2));
    }
}

#[test]
fn one_rank_is_enough_for_flag_16_and_for_an_exclusive_edge() {
    assert!(!is_active(2, &start_node(0, 16), 0));
    assert!(is_active(2, &start_node(0, 16), 1));
    assert!(!is_active(4, &start_node(0, 0), 0));
    assert!(is_active(4, &start_node(0, 0), 1));
}

#[test]
fn visual_and_deprecated_edges_are_never_active() {
    for edge_type in [0, 1, 5] {
        assert!(!is_active(edge_type, &start_node(0, 0), 2));
    }
}

#[test]
fn incoming_edges_decide_by_their_type() {
    let met = |edges: &[(u32, bool)]| edge_requirements_met(edges.iter().copied());
    assert!(met(&[]));
    assert!(met(&[(0, false), (1, false), (5, false)]));
    assert!(met(&[(2, false), (2, true)]));
    assert!(!met(&[(2, false), (2, false)]));
    assert!(met(&[(3, true), (3, true)]));
    assert!(!met(&[(2, true), (3, true), (3, false)]));
    assert!(met(&[(2, true), (4, false)]));
    assert!(!met(&[(2, true), (4, true)]));
}
