//! Rank changes of the active talent config (clean room answer 464).
use super::ranks::{ConfigRanks, SUB_TREE_SELECTION, is_choice};
use super::{check_edge_requirements, check_has_currency, is_node_visible};
use crate::lua_api::SimState;
use crate::traits::{TRAIT_NODE_DB, TraitNodeInfo};

/// The check of `C_Traits.CanPurchaseRank`, also used before each purchase.
pub(super) fn can_purchase(sim: &SimState, node: &TraitNodeInfo, entry: u32) -> bool {
    can_repurchase(sim, node, entry) && check_has_currency(node.id, sim)
}

/// A change of the chosen entry buys its ranks again without the currency check.
fn can_repurchase(sim: &SimState, node: &TraitNodeInfo, entry: u32) -> bool {
    let ranks = ConfigRanks::active(sim);
    ranks.allows_entry(node, entry)
        && is_node_visible(node, ranks.character.spec)
        && ranks.character.is_available(node)
        && check_edge_requirements(node, ranks)
}

fn add_rank(sim: &mut SimState, node: &TraitNodeInfo, entry: u32) {
    let rank = ConfigRanks::active(sim).purchased(node);
    if is_choice(node) {
        sim.talents.set_node_selection(node.id, Some(entry));
    }
    sim.talents.set_node_rank(node.id, rank + 1);
}

fn purchase_entry(sim: &mut SimState, node: &TraitNodeInfo, entry: u32, ignore_cost: bool) -> bool {
    let can_purchase =
        can_repurchase(sim, node, entry) && (ignore_cost || check_has_currency(node.id, sim));
    if can_purchase {
        add_rank(sim, node, entry);
    }
    can_purchase
}

/// `C_Traits.PurchaseRank`; a choice node without a choice has no entry to buy.
pub(super) fn purchase_next(sim: &mut SimState, node: u32) -> bool {
    TRAIT_NODE_DB
        .get(&node)
        .is_some_and(|node| purchase_next_rank(sim, node, false))
}

fn purchase_next_rank(sim: &mut SimState, node: &TraitNodeInfo, ignore_cost: bool) -> bool {
    let next = ConfigRanks::active(sim).next_entry(node);
    next.is_some_and(|entry| purchase_entry(sim, node, entry, ignore_cost))
}

/// Remove all purchased ranks of a node, and its choice.
pub(super) fn refund(sim: &mut SimState, node: u32) {
    if TRAIT_NODE_DB.get(&node).is_some_and(is_choice) {
        sim.talents.set_node_selection(node, None);
    }
    sim.talents.set_node_rank(node, 0);
}

/// `C_Traits.SetSelection`; returns true when the node changed or was cleared.
pub(super) fn select(sim: &mut SimState, node: u32, entry: Option<u32>) -> bool {
    let Some(node) = TRAIT_NODE_DB.get(&node) else {
        return false;
    };
    let Some(entry) = entry.filter(|&entry| entry != 0) else {
        refund(sim, node.id);
        return true;
    };
    let ranks = ConfigRanks::active(sim).purchased(node);
    if ranks == 0 {
        return purchase_entry(sim, node, entry, false);
    }
    let is_other_choice = is_choice(node)
        && node.entry_ids.contains(&entry)
        && ConfigRanks::active(sim).choice(node) != Some(entry);
    if is_other_choice {
        change_choice(sim, node, entry, ranks);
    }
    is_other_choice
}

/// UNKNOWN: whether native restores the old entry when a purchase fails. It stays refunded here.
fn change_choice(sim: &mut SimState, node: &TraitNodeInfo, entry: u32, ranks: u32) {
    refund(sim, node.id);
    for _ in 0..ranks {
        if !can_repurchase(sim, node, entry) {
            return;
        }
        add_rank(sim, node, entry);
    }
}

/// `C_Traits.TryPurchaseAllRanks` and `PurchaseAllRanks`; true also when it buys nothing.
pub(crate) fn purchase_all(sim: &mut SimState, node: u32, ignore_cost: bool) -> bool {
    let Some(node) = TRAIT_NODE_DB.get(&node) else {
        return false;
    };
    if node.node_type == SUB_TREE_SELECTION {
        return false;
    }
    let needs_choice = is_choice(node) && ConfigRanks::active(sim).choice(node).is_none();
    if needs_choice && let [first, _, ..] = node.entry_ids {
        purchase_entry(sim, node, *first, ignore_cost);
    }
    while purchase_next_rank(sim, node, ignore_cost) {}
    true
}
