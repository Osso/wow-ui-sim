//! The test of a `TraitCond` row (clean room answer 466).
use super::{class_talent_tree_for_spec, spec_set_contains_spec};
use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::SimState;
use crate::lua_api::globals::hero_talents::node_price;
use crate::traits::{TRAIT_COND_DB, TRAIT_NODE_DB, TraitCondInfo, TraitNodeInfo};
use std::collections::HashMap;
use std::sync::LazyLock;

/// `Enum.TraitConditionType`.
const AVAILABLE: u32 = 0;
const VISIBLE: u32 = 1;
const GRANTED: u32 = 2;
const RANKS_ALLOWED: u32 = 5;
/// Only PTR reads it in the test of a condition.
pub const ALWAYS_MET: u32 = 2;
pub const SUFFICIENT: u32 = 4;

/// The character whose talents a config holds.
#[derive(Clone, Copy)]
pub struct Character<'a> {
    pub sim: &'a SimState,
    pub spec: Option<u32>,
    pub level: i32,
    /// The purchased ranks of the config.
    pub ranks: &'a HashMap<u32, u32>,
}

impl Character<'_> {
    /// Each field that the row has must be met.
    pub fn meets(self, cond: &TraitCondInfo) -> bool {
        is_always_met(cond)
            || (self.has_quest(cond.quest_id)
                && self.has_achievement(cond.achievement_id)
                && spec_set_contains_spec(cond.spec_set_id, self.spec)
                && self.has_level(cond.required_level)
                && self.has_spent(cond))
    }

    /// The test behind `isVisible`; an edge to a node that fails it is left out (clean room answer
    /// 468, parts 1 and 2).
    pub fn sees(self, node: &TraitNodeInfo) -> bool {
        pool_is_met(conditions(node, VISIBLE), |cond| self.meets(cond))
    }

    /// The test of the `Available` conditions (clean room answer 467, part 2).
    pub fn is_available(self, node: &TraitNodeInfo) -> bool {
        pool_is_met(conditions(node, AVAILABLE), |cond| self.meets(cond))
    }

    /// The highest value of the met `RanksAllowed` conditions. Our rows hold no conditions of
    /// entries.
    pub(super) fn ranks_allowed(self, node: &TraitNodeInfo) -> Option<u32> {
        conditions(node, RANKS_ALLOWED)
            .filter(|cond| self.meets(cond))
            .map(|cond| cond.granted_ranks)
            .max()
    }

    /// The sum of the met `Granted` conditions. This is the rule of the client; the rule of the
    /// server is UNKNOWN.
    pub(super) fn granted_ranks(self, node: &TraitNodeInfo) -> u32 {
        conditions(node, GRANTED)
            .filter(|cond| self.is_granted(cond))
            .map(|cond| cond.granted_ranks)
            .sum()
    }

    /// Only the first field that the row has counts; a row without one grants nothing.
    fn is_granted(self, cond: &TraitCondInfo) -> bool {
        if is_always_met(cond) {
            true
        } else if cond.quest_id != 0 {
            self.has_quest(cond.quest_id)
        } else if cond.achievement_id != 0 {
            self.has_achievement(cond.achievement_id)
        } else if cond.spec_set_id != 0 {
            spec_set_contains_spec(cond.spec_set_id, self.spec)
        } else {
            cond.required_level != 0 && self.has_level(cond.required_level)
        }
    }

    fn has_quest(self, quest: u32) -> bool {
        let completed = &self.sim.quest_log_entries.completed_quest_ids;
        quest == 0 || completed.contains(&(quest as i32))
    }

    fn has_achievement(self, achievement: u32) -> bool {
        let earned = &self.sim.world.earned_achievements;
        achievement == 0 || earned.contains(&(achievement as i32))
    }

    fn has_level(self, level: u32) -> bool {
        self.level >= level as i32
    }

    /// A row without a scope has no such test. The amount 0 means that nothing may be spent there
    /// (clean room answer 468, part 2).
    fn has_spent(self, cond: &TraitCondInfo) -> bool {
        if !has_scope(cond) {
            return true;
        }
        let spent = self.spent_in_scope(cond);
        match cond.spent_amount {
            0 => spent == 0,
            amount => spent >= amount,
        }
    }

    /// The amount that is still to be spent (clean room answer 502, G4).
    pub fn missing_spent(self, cond: &TraitCondInfo) -> Option<u32> {
        if cond.spent_amount == 0 || cond.flags & ALWAYS_MET != 0 {
            None
        } else if has_scope(cond) {
            Some(cond.spent_amount.saturating_sub(self.spent_in_scope(cond)))
        } else {
            Some(0)
        }
    }

    /// A row with a currency counts the price of the purchased ranks (clean room answer 502, G5),
    /// another row counts the ranks.
    fn spent_in_scope(self, cond: &TraitCondInfo) -> u32 {
        let currencies = &self.sim.talents.node_currency_map;
        let is_in_scope = |node: &TraitNodeInfo| {
            let currency = currencies.get(&node.id).copied();
            (cond.currency_id == 0 || currency == Some(cond.currency_id))
                && (cond.group_id == 0 || node.group_ids.contains(&cond.group_id))
                && (cond.node_id == 0 || node.id == cond.node_id)
                && (cond.entry_id == 0 || node.entry_ids.contains(&cond.entry_id))
        };
        let ranks = self.ranks.iter();
        ranks
            .filter(|(id, _)| TRAIT_NODE_DB.get(id).is_some_and(is_in_scope))
            .map(|(&id, &rank)| match cond.currency_id {
                0 => rank,
                _ => rank * node_price(id),
            })
            .sum()
    }
}

pub fn has_scope(cond: &TraitCondInfo) -> bool {
    [cond.currency_id, cond.group_id, cond.node_id, cond.entry_id] != [0; 4]
}

fn is_always_met(cond: &TraitCondInfo) -> bool {
    ACTIVE == ClientProfile::Ptr && cond.flags & ALWAYS_MET != 0
}

/// One met condition with the flag is enough; without one, all conditions without the flag must be
/// met. An empty pool is met.
pub fn pool_is_met(
    pool: impl Iterator<Item = &'static TraitCondInfo>,
    is_met: impl Fn(&TraitCondInfo) -> bool,
) -> bool {
    let (sufficient, required): (Vec<_>, Vec<_>) =
        pool.partition(|cond| cond.flags & SUFFICIENT != 0);
    sufficient.iter().any(|cond| is_met(cond))
        || (required.iter().all(|cond| is_met(cond))
            && (sufficient.is_empty() || !required.is_empty()))
}

/// The nodes in the class talent tree of a specialization that a condition can grant.
pub(super) fn nodes_with_grants(spec: Option<u32>) -> &'static [u32] {
    static NODES: LazyLock<HashMap<u32, Vec<u32>>> = LazyLock::new(|| {
        let mut nodes = HashMap::<u32, Vec<u32>>::new();
        for node in TRAIT_NODE_DB.values() {
            if conditions(node, GRANTED).next().is_some() {
                nodes.entry(node.tree_id).or_default().push(node.id);
            }
        }
        nodes
    });
    let tree = spec.and_then(class_talent_tree_for_spec);
    tree.and_then(|tree| NODES.get(&tree))
        .map_or(&[], Vec::as_slice)
}

/// The own conditions of a node and those of its groups.
pub(super) fn conditions(
    node: &TraitNodeInfo,
    kind: u32,
) -> impl Iterator<Item = &'static TraitCondInfo> {
    let ids = node.cond_ids.iter().chain(node.group_cond_ids);
    ids.filter_map(|id| TRAIT_COND_DB.get(id))
        .filter(move |cond| cond.cond_type == kind)
}
