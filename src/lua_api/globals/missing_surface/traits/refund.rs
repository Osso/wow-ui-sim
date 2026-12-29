//! Refunds of the active talent config (clean room answer 467, part 1).
//! Known gap: the client remembers the dependents that it refunds, for `CascadeRepurchaseRanks`.
//! The stock UI has that function turned off.
use super::check_edge_requirements;
use super::purchase::refund;
use super::ranks::{ConfigRanks, NEVER_PURCHASABLE};
use crate::lua_api::SimState;
use crate::traits::{TRAIT_NODE_DB, TraitNodeInfo};
use std::cmp::Reverse;

/// The answer of a function that changes ranks, and the nodes that it changed.
pub(super) struct RankChange {
    pub(super) success: bool,
    pub(super) nodes: Vec<u32>,
}

/// `C_Traits.RefundRank`. A class talent also gives back the talents that need it, and the answer
/// is always true.
pub(super) fn refund_rank(sim: &mut SimState, node: u32) -> RankChange {
    let node = TRAIT_NODE_DB.get(&node);
    match node.filter(|node| ConfigRanks::active(sim).is_class_talent(node)) {
        Some(node) => RankChange {
            success: true,
            nodes: refund_with_dependents(sim, node),
        },
        None => refund_checked(sim, node, 1),
    }
}

/// `C_Traits.RefundAllRanks`: rank by rank until the first refusal.
pub(super) fn refund_all_ranks(sim: &mut SimState, node: u32) -> RankChange {
    let node = TRAIT_NODE_DB.get(&node);
    let ranks = node.map_or(0, |node| ConfigRanks::active(sim).purchased(node));
    refund_checked(sim, node, ranks)
}

fn refund_checked(sim: &mut SimState, node: Option<&TraitNodeInfo>, ranks: u32) -> RankChange {
    let Some(node) = node else {
        return RankChange {
            success: false,
            nodes: Vec::new(),
        };
    };
    let refunded = (0..ranks)
        .take_while(|_| refund_one_checked(sim, node))
        .count() as u32;
    RankChange {
        success: refunded == ranks,
        nodes: (refunded > 0).then_some(node.id).into_iter().collect(),
    }
}

/// Refused when a purchased talent needs the rank.
fn refund_one_checked(sim: &mut SimState, node: &TraitNodeInfo) -> bool {
    let rank = ConfigRanks::active(sim).purchased(node);
    if rank == 0 || node.flags & NEVER_PURCHASABLE != 0 {
        return false;
    }
    let supported = supported_nodes(sim);
    let choice = sim.talents.node_selections.get(&node.id).copied();
    remove_one(sim, node, rank);
    let is_free = unsupported_nodes(sim, &supported).is_empty();
    if !is_free {
        sim.talents.set_node_selection(node.id, choice);
        sim.talents.set_node_rank(node.id, rank);
    }
    is_free
}

/// The changed nodes: the dependents from the lowest one up, then the node.
fn refund_with_dependents(sim: &mut SimState, node: &TraitNodeInfo) -> Vec<u32> {
    let rank = ConfigRanks::active(sim).purchased(node);
    if rank == 0 {
        return Vec::new();
    }
    let mut supported = supported_nodes(sim);
    supported.retain(|other| other.id != node.id);
    remove_one(sim, node, rank);
    let mut dependents = Vec::new();
    loop {
        let lost = unsupported_nodes(sim, &supported);
        if lost.is_empty() {
            break;
        }
        for lost in lost {
            refund(sim, lost.id);
            dependents.push(lost);
        }
    }
    dependents.sort_by_key(|dependent| (Reverse(dependent.pos_y), dependent.id));
    let dependents = dependents.iter().map(|dependent| dependent.id);
    dependents.chain([node.id]).collect()
}

fn remove_one(sim: &mut SimState, node: &TraitNodeInfo, rank: u32) {
    if rank == 1 {
        refund(sim, node.id);
    } else {
        sim.talents.set_node_rank(node.id, rank - 1);
    }
}

/// The edges and the `Available` conditions of the node are met.
pub(super) fn is_supported(sim: &SimState, node: &TraitNodeInfo) -> bool {
    let ranks = ConfigRanks::active(sim);
    check_edge_requirements(node, ranks) && ranks.character.is_available(node)
}

/// The purchased nodes whose edges and conditions are met. A node that the host gave ranks without
/// its requirements is not in the list, so no refund takes it.
fn supported_nodes(sim: &SimState) -> Vec<&'static TraitNodeInfo> {
    let purchased = sim.talents.node_ranks.keys();
    purchased
        .filter_map(|id| TRAIT_NODE_DB.get(id))
        .filter(|node| is_supported(sim, node))
        .collect()
}

/// The nodes of the list that still have ranks and lost a requirement.
fn unsupported_nodes(
    sim: &SimState,
    nodes: &[&'static TraitNodeInfo],
) -> Vec<&'static TraitNodeInfo> {
    let ranks = ConfigRanks::active(sim);
    let nodes = nodes.iter().copied();
    nodes
        .filter(|node| ranks.purchased(node) > 0 && !is_supported(sim, node))
        .collect()
}
