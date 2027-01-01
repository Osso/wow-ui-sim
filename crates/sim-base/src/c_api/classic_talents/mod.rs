//! Learned and previewed talents of the Vanilla, TBC and Wrath talent trees.
//!
//! See `docs/specs/classic-talents.md`.

pub mod catalog;
use std::collections::HashMap;
const POINTS_PER_TIER: u32 = 5;

/// Ranks keyed by `(one-based talent group, talent ID)`.
#[derive(Debug, Default)]
pub struct ClassicTalentState {
    pub learned: HashMap<(u32, u32), u32>,
    pub pending: HashMap<(u32, u32), u32>,
}

/// Which ranks a query counts.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Ranks {
    Learned,
    /// Learned ranks plus preview points.
    Preview,
}

impl ClassicTalentState {
    pub fn rank(&self, group: u32, talent_id: u32, ranks: Ranks) -> u32 {
        let learned = self.learned.get(&(group, talent_id)).copied().unwrap_or(0);
        match ranks {
            Ranks::Learned => learned,
            Ranks::Preview => learned + self.pending(group, talent_id),
        }
    }

    pub fn pending(&self, group: u32, talent_id: u32) -> u32 {
        self.pending.get(&(group, talent_id)).copied().unwrap_or(0)
    }

    pub fn points_in_tab(&self, group: u32, tab: &catalog::Tab, ranks: Ranks) -> u32 {
        tab.talents
            .iter()
            .map(|talent| self.rank(group, talent.id, ranks))
            .sum()
    }

    pub fn pending_points(&self, group: u32) -> u32 {
        self.pending
            .iter()
            .filter(|((g, _), _)| *g == group)
            .map(|(_, points)| points)
            .sum()
    }

    pub fn prerequisite_met(&self, group: u32, talent: &catalog::Talent, ranks: Ranks) -> bool {
        talent
            .prerequisites
            .iter()
            .all(|&(id, required)| self.rank(group, id, ranks) >= required)
    }

    /// Tier and prerequisite rules for one more point, at the given ranks.
    pub fn can_raise(
        &self,
        group: u32,
        tab: &catalog::Tab,
        talent: &catalog::Talent,
        ranks: Ranks,
    ) -> bool {
        self.rank(group, talent.id, ranks) < talent.max_rank()
            && self.points_in_tab(group, tab, ranks) >= (talent.tier - 1) * POINTS_PER_TIER
            && self.prerequisite_met(group, talent, ranks)
    }

    /// Every ranked talent still has its tier points and prerequisites.
    pub fn is_valid(&self, group: u32, tab: &catalog::Tab) -> bool {
        tab.talents
            .iter()
            .filter(|talent| self.rank(group, talent.id, Ranks::Preview) > 0)
            .all(|talent| {
                let below: u32 = tab
                    .talents
                    .iter()
                    .filter(|other| other.tier < talent.tier)
                    .map(|other| self.rank(group, other.id, Ranks::Preview))
                    .sum();
                below >= (talent.tier - 1) * POINTS_PER_TIER
                    && self.prerequisite_met(group, talent, Ranks::Preview)
            })
    }
}
