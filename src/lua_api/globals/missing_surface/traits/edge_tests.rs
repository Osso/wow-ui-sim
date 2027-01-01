//! Edge rules that no node of our trait rows shows: flag 16 and the edge types 3 and 4.
//! Native evidence: clean room answer 451, parts 2 and 5.

use super::conditions::{Character, pool_is_met};
use super::gates::comes_before;
use super::refund::is_supported;
use super::{ConfigRanks, edge_requirements_met};
use crate::lua_api::SimState;
use crate::specializations::SPECS;
use crate::traits::{TRAIT_NODE_DB, TraitCondInfo, TraitNodeInfo};
use std::collections::HashMap;

const NODE: u32 = 1;
/// A stock entry with two ranks.
const TWO_RANK_ENTRY: &[u32] = if cfg!(feature = "client-wowforever") {
    &[128295]
} else {
    &[136483]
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
        selections: &selections,
        character: Character {
            sim: &sim,
            spec: None,
            level: 1,
            ranks: &ranks,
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

/// Clean room answer 467, part 2b. The spent amount 1 marks a met condition here.
#[test]
fn one_sufficient_condition_or_all_others_open_a_node() {
    const fn cond(flags: u32, spent_amount: u32) -> TraitCondInfo {
        TraitCondInfo {
            id: 0,
            cond_type: 0,
            tree_id: 0,
            granted_ranks: 0,
            quest_id: 0,
            achievement_id: 0,
            spec_set_id: 0,
            group_id: 0,
            node_id: 0,
            entry_id: 0,
            currency_id: 0,
            spent_amount,
            flags,
            required_level: 0,
        }
    }
    static MET: TraitCondInfo = cond(1, 1);
    static UNMET: TraitCondInfo = cond(1, 0);
    static ENOUGH: TraitCondInfo = cond(4, 1);
    static NOT_ENOUGH: TraitCondInfo = cond(4, 0);
    let met = |pool: &[&'static TraitCondInfo]| {
        pool_is_met(pool.iter().copied(), |cond| cond.spent_amount == 1)
    };
    assert!(met(&[]));
    assert!(met(&[&MET, &MET]));
    assert!(!met(&[&MET, &UNMET]));
    assert!(met(&[&UNMET, &ENOUGH]));
    assert!(met(&[&MET, &NOT_ENOUGH]));
    assert!(!met(&[&NOT_ENOUGH]));
}

#[test]
fn the_first_ranks_of_each_specialization_meet_their_requirements() {
    for spec in SPECS {
        let mut sim = SimState::default();
        // The hero talents start at level 71.
        sim.player.level = 71;
        sim.talents.switch_to_spec(spec.id);
        for id in sim.talents.node_ranks.keys() {
            let node = TRAIT_NODE_DB.get(id).unwrap();
            assert!(
                ConfigRanks::active(&sim).character.sees(node),
                "{} {id}",
                spec.id
            );
            assert!(is_supported(&sim, node), "{} {id}", spec.id);
        }
    }
}

/// Clean room answer 502, G2.
#[test]
fn nodes_with_a_small_difference_in_height_are_in_one_row() {
    let at = |id, pos_x, pos_y| TraitNodeInfo {
        id,
        pos_x,
        pos_y,
        ..start_node(0, 0)
    };
    assert!(comes_before(&at(2, 100, 80), &at(1, 0, 100)));
    assert!(!comes_before(&at(2, 100, 81), &at(1, 0, 100)));
    assert!(comes_before(&at(1, 0, 100), &at(2, 100, 81)));
    assert!(comes_before(&at(1, 0, 100), &at(2, 0, 81)));
}
