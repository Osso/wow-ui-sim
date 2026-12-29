//! The test of a `TraitCond` row (clean room answer 466).
use super::spec_set_contains_spec;
use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::SimState;
use crate::traits::{TRAIT_COND_DB, TraitCondInfo, TraitNodeInfo};

/// `Enum.TraitConditionType`.
const GRANTED: u32 = 2;
const RANKS_ALLOWED: u32 = 5;
/// `TraitCond.Flags`; only PTR reads it.
const ALWAYS_MET: u32 = 2;

/// The character whose talents a config holds.
#[derive(Clone, Copy)]
pub(super) struct Character<'a> {
    pub(super) sim: &'a SimState,
    pub(super) spec: Option<u32>,
}

impl Character<'_> {
    /// Each field that the row has must be met.
    pub(super) fn meets(self, cond: &TraitCondInfo) -> bool {
        is_always_met(cond)
            || (self.has_quest(cond.quest_id)
                && self.has_achievement(cond.achievement_id)
                && spec_set_contains_spec(cond.spec_set_id, self.spec)
                && self.has_level(cond.required_level)
                && self.has_spent(cond))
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
        self.sim.player.level as u32 >= level
    }

    fn has_spent(self, cond: &TraitCondInfo) -> bool {
        let spent = |currency| self.sim.talents.spent_for_currency(currency);
        cond.currency_id == 0 || spent(cond.currency_id) >= cond.spent_amount
    }
}

fn is_always_met(cond: &TraitCondInfo) -> bool {
    ACTIVE == ClientProfile::Ptr && cond.flags & ALWAYS_MET != 0
}

fn conditions(node: &TraitNodeInfo, kind: u32) -> impl Iterator<Item = &'static TraitCondInfo> {
    let ids = node.cond_ids.iter().chain(node.group_cond_ids);
    ids.filter_map(|id| TRAIT_COND_DB.get(id))
        .filter(move |cond| cond.cond_type == kind)
}
