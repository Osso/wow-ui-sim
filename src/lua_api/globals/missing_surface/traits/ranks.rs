//! The rank limits of a trait node in one talent config (clean room answers 464 and 466).
use super::conditions::Character;
use super::{
    ACTIVE_AT_FIRST_RANK, MUTUALLY_EXCLUSIVE, REQUIRED_FOR_AVAILABILITY,
    SUFFICIENT_FOR_AVAILABILITY, class_talent_tree_for_spec, config_loadout,
    level_for_config_query, rank_at, spec_id_for_config_query,
};
use crate::lua_api::SimState;
use crate::traits::{TRAIT_ENTRY_DB, TRAIT_NODE_DB, TraitNodeInfo};
use std::collections::HashMap;

/// `Enum.TraitNodeFlag.NeverPurchasable`; it also blocks refunds.
pub(super) const NEVER_PURCHASABLE: u32 = 2;
/// `Enum.TraitNodeType`.
const TIERED: u32 = 1;
const SELECTION: u32 = 2;
pub(super) const SUB_TREE_SELECTION: u32 = 3;

pub(super) fn is_choice(node: &TraitNodeInfo) -> bool {
    matches!(node.node_type, SELECTION | SUB_TREE_SELECTION)
}

pub(super) fn entry_max_ranks(entry: u32) -> u32 {
    TRAIT_ENTRY_DB
        .get(&entry)
        .map_or(1, |entry| entry.max_ranks)
}

/// The purchased ranks and the chosen entries of one talent config.
#[derive(Clone, Copy)]
pub(super) struct ConfigRanks<'a> {
    pub(super) selections: &'a HashMap<u32, u32>,
    pub(super) character: Character<'a>,
}

impl<'a> ConfigRanks<'a> {
    pub(super) fn active(sim: &'a SimState) -> Self {
        Self::of_config(sim, sim.talents.active_config_id)
    }

    pub(super) fn of_config(sim: &'a SimState, config: i32) -> Self {
        let talents = &sim.talents;
        let (ranks, selections) = config_loadout(sim, config)
            .map_or((&talents.node_ranks, &talents.node_selections), |loadout| {
                (&loadout.node_ranks, &loadout.node_selections)
            });
        let character = Character {
            sim,
            spec: spec_id_for_config_query(config, sim),
            level: level_for_config_query(config, sim),
            ranks,
        };
        Self {
            selections,
            character,
        }
    }

    /// The hero tree that the visible selection node chooses. Below the level of that node there is
    /// none (INFERRED).
    pub(super) fn hero_subtree(self) -> Option<u32> {
        let mut choices = self.selections.iter();
        choices.find_map(|(node, entry)| {
            let node = TRAIT_NODE_DB.get(node)?;
            let sub_tree = TRAIT_ENTRY_DB.get(entry)?.sub_tree_id;
            (sub_tree != 0 && self.character.sees(node)).then_some(sub_tree)
        })
    }

    pub(super) fn purchased(self, node: &TraitNodeInfo) -> u32 {
        rank_at(self.character.ranks, Some(node.id))
    }

    /// The purchased ranks and the ranks that the conditions grant. A grant gives no choice.
    pub(super) fn owned(self, node: &TraitNodeInfo) -> u32 {
        let purchased = self.purchased(node);
        if is_choice(node) {
            return purchased;
        }
        (purchased + self.granted(node)).min(self.total_max_ranks(node))
    }

    /// Only a tiered node gets its grants also while it is hidden or not available (clean room
    /// answer 467, part 3).
    fn granted(self, node: &TraitNodeInfo) -> u32 {
        let character = self.character;
        let is_open =
            node.node_type == TIERED || (character.sees(node) && character.is_available(node));
        if is_open {
            character.granted_ranks(node)
        } else {
            0
        }
    }

    /// The chosen entry of a choice node; there is none without a rank.
    pub(super) fn choice(self, node: &TraitNodeInfo) -> Option<u32> {
        let entry = self.selections.get(&node.id).copied();
        entry.filter(|_| is_choice(node) && self.purchased(node) > 0)
    }

    /// The ranks that the node can have now: all of them, or the lower limit of its conditions.
    pub(super) fn max_ranks(self, node: &TraitNodeInfo) -> u32 {
        let total = self.total_max_ranks(node);
        let allowed = self.character.ranks_allowed(node);
        allowed
            .filter(|&ranks| ranks > 0)
            .unwrap_or(total)
            .min(total)
    }

    /// The maximum of the chosen entry; 1 for a choice node without a choice.
    pub(super) fn total_max_ranks(self, node: &TraitNodeInfo) -> u32 {
        match node.node_type {
            SELECTION | SUB_TREE_SELECTION => self.choice(node).map_or(1, entry_max_ranks),
            TIERED => node.entry_ids.iter().copied().map(entry_max_ranks).sum(),
            _ => node.entry_ids.first().copied().map_or(1, entry_max_ranks),
        }
    }

    pub(super) fn has_free_rank(self, node: &TraitNodeInfo) -> bool {
        node.flags & NEVER_PURCHASABLE == 0 && self.owned(node) < self.max_ranks(node)
    }

    /// The value of `canRefundRank`. Native reads no rank for a class or specialization talent, so
    /// it is true for a node without ranks (clean room answer 466, part 2c).
    pub(super) fn can_refund(self, node: &TraitNodeInfo) -> bool {
        self.is_class_talent(node) || self.purchased(node) > 0
    }

    /// A class or specialization talent: no hero talent and no choice of a hero tree.
    pub(super) fn is_class_talent(self, node: &TraitNodeInfo) -> bool {
        let class_tree = self.character.spec.and_then(class_talent_tree_for_spec);
        class_tree == Some(node.tree_id)
            && node.sub_tree_id == 0
            && node.node_type != SUB_TREE_SELECTION
    }

    /// The entry that gets the next rank: the chosen entry, or the first entry that is not full.
    pub(super) fn next_entry(self, node: &TraitNodeInfo) -> Option<u32> {
        if is_choice(node) {
            return self.choice(node);
        }
        if node.node_type != TIERED {
            return node.entry_ids.first().copied();
        }
        let mut full = 0;
        node.entry_ids.iter().copied().find(|&entry| {
            full += entry_max_ranks(entry);
            self.owned(node) < full
        })
    }

    /// The entries that have a rank, in the order of the node.
    pub(super) fn ranked_entries(self, node: &TraitNodeInfo) -> Vec<u32> {
        if is_choice(node) {
            return self.choice(node).into_iter().collect();
        }
        let mut left = self.owned(node);
        let has_rank = |&entry: &u32| {
            let is_ranked = left > 0;
            left = left.saturating_sub(entry_max_ranks(entry));
            is_ranked
        };
        node.entry_ids
            .iter()
            .copied()
            .take_while(has_rank)
            .collect()
    }

    /// The limits for one more rank of `entry`. Each entry of a choice node is open until one has
    /// a rank.
    pub(super) fn allows_entry(self, node: &TraitNodeInfo, entry: u32) -> bool {
        let is_open = match self.next_entry(node) {
            Some(next) => next == entry,
            None => is_choice(node) && node.entry_ids.contains(&entry),
        };
        is_open && self.has_free_rank(node)
    }

    /// Native reads only the start node (clean room answer 451, part 2).
    pub(super) fn is_edge_active(self, edge_type: u32, start: &TraitNodeInfo) -> bool {
        let required = match edge_type {
            MUTUALLY_EXCLUSIVE => 1,
            SUFFICIENT_FOR_AVAILABILITY | REQUIRED_FOR_AVAILABILITY => {
                if start.flags & ACTIVE_AT_FIRST_RANK != 0 {
                    1
                } else {
                    self.max_ranks(start)
                }
            }
            _ => return false,
        };
        self.owned(start) >= required
    }
}
