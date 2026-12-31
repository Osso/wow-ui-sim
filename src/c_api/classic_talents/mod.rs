//! Learned and previewed talents of the Vanilla, TBC and Wrath talent trees.
//!
//! See `docs/specs/classic-talents.md`.

pub mod catalog;
mod tooltip;

use crate::client_profile::DEFAULT_MAX_PLAYER_LEVEL;
use crate::lua_api::state::{SimState, WrathTalentPrerequisite, WrathTalentRow};
use std::collections::HashMap;

pub(crate) use tooltip::{talent_link, tooltip_lines};
#[cfg(any(feature = "client-era", feature = "client-anniversary"))]
pub(crate) mod spec_info;

/// The first talent point arrives at level 10.
const LEVELS_WITHOUT_POINTS: i32 = 9;
const POINTS_PER_TIER: u32 = 5;

/// Ranks keyed by `(one-based talent group, talent ID)`.
#[derive(Debug, Default)]
pub struct ClassicTalentState {
    learned: HashMap<(u32, u32), u32>,
    pending: HashMap<(u32, u32), u32>,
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

    fn pending(&self, group: u32, talent_id: u32) -> u32 {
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
    fn can_raise(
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
    fn is_valid(&self, group: u32, tab: &catalog::Tab) -> bool {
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

pub fn class_id(sim: &SimState) -> u32 {
    sim.player.class_index.max(0) as u32
}

/// One-based active talent group. Only Wrath has a second group.
pub fn active_group(sim: &SimState) -> u32 {
    #[cfg(feature = "client-wrath")]
    return sim.wrath_legacy.player_talent_group + 1;
    #[cfg(not(feature = "client-wrath"))]
    {
        let _ = sim;
        1
    }
}

pub fn group_count(sim: &SimState) -> u32 {
    #[cfg(feature = "client-wrath")]
    return sim.wrath_legacy.talent_group_counts.player;
    #[cfg(not(feature = "client-wrath"))]
    {
        let _ = sim;
        1
    }
}

/// Catalog talents of one tab with the group's ranks, in talent index order.
pub fn rows(sim: &SimState, group: u32, tab_index: u32) -> Vec<WrathTalentRow> {
    let Some(tab) = catalog::class_tab(class_id(sim), tab_index) else {
        return Vec::new();
    };
    tab.talents
        .iter()
        .map(|talent| row(&sim.classic_talents, group, tab, talent))
        .collect()
}

fn row(
    talents: &ClassicTalentState,
    group: u32,
    tab: &catalog::Tab,
    talent: &catalog::Talent,
) -> WrathTalentRow {
    WrathTalentRow {
        name: talent.name.to_string(),
        icon: None,
        tier: talent.tier,
        column: talent.column,
        rank: talents.rank(group, talent.id, Ranks::Learned),
        max_rank: talent.max_rank(),
        // Talent DB2 has no flag for this; the Classic frames do not show it.
        exceptional: false,
        meets_prereq: talents.prerequisite_met(group, talent, Ranks::Learned),
        preview_rank: talents.rank(group, talent.id, Ranks::Preview),
        meets_preview_prereq: talents.prerequisite_met(group, talent, Ranks::Preview),
        prerequisites: row_prerequisites(tab, talent),
    }
}

/// Prerequisites as one-based talent indices of the same tab.
fn row_prerequisites(tab: &catalog::Tab, talent: &catalog::Talent) -> Vec<WrathTalentPrerequisite> {
    talent
        .prerequisites
        .iter()
        .filter_map(|&(id, required_rank)| {
            let position = tab.talents.iter().position(|other| other.id == id)?;
            Some(WrathTalentPrerequisite {
                talent_index: position as u32 + 1,
                required_rank,
            })
        })
        .collect()
}

/// Points from levels that no learned talent uses. A supplied Wrath value wins.
pub fn unspent_points(sim: &SimState, group: u32) -> u32 {
    if let Some(&supplied) = sim.wrath_unspent_talent_points.get(&group) {
        return supplied;
    }
    let level = sim.player.level.min(DEFAULT_MAX_PLAYER_LEVEL);
    let total = (level - LEVELS_WITHOUT_POINTS).max(0) as u32;
    let spent: u32 = catalog::class_tabs(class_id(sim))
        .map(|tab| {
            sim.classic_talents
                .points_in_tab(group, tab, Ranks::Learned)
        })
        .sum();
    total.saturating_sub(spent)
}

fn talent_at(
    sim: &SimState,
    tab_index: u32,
    talent_index: u32,
) -> Option<(&'static catalog::Tab, &'static catalog::Talent)> {
    let tab = catalog::class_tab(class_id(sim), tab_index)?;
    let talent = tab.talents.get(talent_index.checked_sub(1)? as usize)?;
    Some((tab, talent))
}

fn spend_points(sim: &mut SimState, group: u32, points: u32) {
    if let Some(supplied) = sim.wrath_unspent_talent_points.get_mut(&group) {
        *supplied = supplied.saturating_sub(points);
    }
}

/// The talent named by the `SetTalent` arguments of this client: Wrath passes
/// `(tabIndex, talentIndex)`, Vanilla and TBC pass `talentID`.
pub fn tooltip_talent_id(sim: &SimState, first: u32, second: u32) -> Option<u32> {
    #[cfg(feature = "client-wrath")]
    return talent_at(sim, first, second).map(|(_, talent)| talent.id);
    #[cfg(not(feature = "client-wrath"))]
    {
        let _ = (sim, second);
        Some(first)
    }
}

/// Learn one rank. Returns false and changes nothing when a rule forbids it.
pub fn learn(sim: &mut SimState, group: u32, tab_index: u32, talent_index: u32) -> bool {
    let Some((tab, talent)) = talent_at(sim, tab_index, talent_index) else {
        return false;
    };
    if unspent_points(sim, group) == 0
        || !sim
            .classic_talents
            .can_raise(group, tab, talent, Ranks::Learned)
    {
        return false;
    }
    *sim.classic_talents
        .learned
        .entry((group, talent.id))
        .or_default() += 1;
    spend_points(sim, group, 1);
    true
}

/// Add or remove preview points on one talent.
pub fn add_preview(
    sim: &mut SimState,
    group: u32,
    tab_index: u32,
    talent_index: u32,
    delta: i32,
) -> bool {
    let Some((tab, talent)) = talent_at(sim, tab_index, talent_index) else {
        return false;
    };
    let mut changed = false;
    for _ in 0..delta.unsigned_abs() {
        let done = if delta > 0 {
            raise_preview(sim, group, tab, talent)
        } else {
            lower_preview(sim, group, tab, talent.id)
        };
        if !done {
            break;
        }
        changed = true;
    }
    changed
}

fn raise_preview(
    sim: &mut SimState,
    group: u32,
    tab: &catalog::Tab,
    talent: &catalog::Talent,
) -> bool {
    let free = unspent_points(sim, group) > sim.classic_talents.pending_points(group);
    if !free
        || !sim
            .classic_talents
            .can_raise(group, tab, talent, Ranks::Preview)
    {
        return false;
    }
    *sim.classic_talents
        .pending
        .entry((group, talent.id))
        .or_default() += 1;
    true
}

fn lower_preview(sim: &mut SimState, group: u32, tab: &catalog::Tab, talent_id: u32) -> bool {
    let talents = &mut sim.classic_talents;
    let pending = talents.pending(group, talent_id);
    if pending == 0 {
        return false;
    }
    talents.pending.insert((group, talent_id), pending - 1);
    if !talents.is_valid(group, tab) {
        talents.pending.insert((group, talent_id), pending);
        return false;
    }
    true
}

/// Learn all preview points of one group. Returns the number of points.
pub fn learn_preview(sim: &mut SimState, group: u32) -> u32 {
    let points = sim.classic_talents.pending_points(group);
    let talents = &mut sim.classic_talents;
    let keys: Vec<_> = talents
        .pending
        .keys()
        .filter(|(g, _)| *g == group)
        .copied()
        .collect();
    for key in keys {
        if let Some(pending) = talents.pending.remove(&key) {
            *talents.learned.entry(key).or_default() += pending;
        }
    }
    spend_points(sim, group, points);
    points
}

/// Forget all ranks and preview points of one group. Returns the number of free points it gives.
pub fn unlearn_all(sim: &mut SimState, group: u32) -> u32 {
    let mut points = 0;
    let talents = &mut sim.classic_talents;
    talents.pending.retain(|(g, _), _| *g != group);
    talents.learned.retain(|(g, _), rank| {
        let keep = *g != group;
        if !keep {
            points += *rank;
        }
        keep
    });
    if let Some(supplied) = sim.wrath_unspent_talent_points.get_mut(&group) {
        *supplied += points;
    }
    points
}

pub fn reset_preview(sim: &mut SimState, group: u32) -> bool {
    let before = sim.classic_talents.pending_points(group);
    sim.classic_talents.pending.retain(|(g, _), _| *g != group);
    before > 0
}
