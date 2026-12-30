use serde::Deserialize;
use std::collections::{BTreeMap, HashMap};
use std::time::Duration;

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Catalog {
    trees: BTreeMap<i64, Tree>,
    talents: BTreeMap<i64, Talent>,
    #[serde(skip)]
    members: HashMap<i64, Vec<i64>>,
}

impl Catalog {
    pub(super) fn index_members(mut self) -> Self {
        for (&id, row) in &self.talents {
            self.members.entry(row.tree_id).or_default().push(id);
        }
        self
    }

    pub(super) fn tree(&self, id: i64) -> Option<(&Tree, &[i64])> {
        let tree = self.trees.get(&id)?;
        let ids = self.members.get(&id).map_or(&[][..], Vec::as_slice);
        Some((tree, ids))
    }

    pub(super) fn talent(&self, id: i64) -> Option<&Talent> {
        self.talents.get(&id)
    }
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct Tree {
    pub title: String,
    pub texture_kit: String,
    pub is_class_agnostic: bool,
    pub is_themed: bool,
    pub feature_type: i64,
    pub feature_subtype: i64,
    #[serde(rename = "currencyID")]
    pub currency_id: Option<i64>,
    #[serde(default)]
    pub tree_type: i64,
    #[serde(default)]
    pub garrison_type: i64,
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct Talent {
    #[serde(rename = "treeID")]
    pub tree_id: i64,
    pub name: String,
    pub description: String,
    pub icon: i64,
    pub tier: i64,
    pub ui_order: i64,
    #[serde(rename = "type")]
    pub talent_type: i64,
    #[serde(rename = "prerequisiteTalentID")]
    pub prerequisite: Option<i64>,
    pub ignore_talent: bool,
    pub ability: Option<Ability>,
    pub socket_info: Option<Socket>,
    pub ranks: Vec<Rank>,
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct Ability {
    pub id: i64,
    pub name: String,
    pub description: String,
    pub icon: i64,
    pub is_trait: bool,
    pub is_specialization: bool,
    pub temporary: bool,
    pub category: Option<String>,
    pub counters: Vec<Counter>,
    pub is_empty_slot: bool,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Counter {
    pub name: String,
    pub description: String,
    pub icon: i64,
    pub factor: f64,
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct Socket {
    pub socket_type: i64,
    pub socket_subtype: i64,
    #[serde(default)]
    pub misc0: i64,
    #[serde(default)]
    pub misc1: i64,
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct Rank {
    pub index: i64,
    #[serde(rename = "perkSpellID")]
    pub perk_spell_id: i64,
    pub duration: i64,
    pub costs: Vec<CurrencyCost>,
    pub gold_cost: i64,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct CurrencyCost {
    pub currency_type: i64,
    pub currency_quantity: i64,
}

#[derive(Clone, Debug, Default)]
pub(crate) struct ProgressSnapshot {
    pub(super) observed_at: i64,
    pub(super) clock_elapsed: Duration,
    pub(super) talents: HashMap<i64, TalentProgress>,
}

impl ProgressSnapshot {
    pub(super) fn now(&self, elapsed: Duration) -> i64 {
        let seconds = elapsed.saturating_sub(self.clock_elapsed).as_secs();
        self.observed_at.saturating_add_unsigned(seconds)
    }
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct TalentProgress {
    pub rank: i64,
    pub selected: bool,
    pub availability: Option<i64>,
    pub active_research: Option<ActiveResearch>,
    pub condition_met: Option<bool>,
    pub player_condition_reason: Option<String>,
    pub research_description: Option<String>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct ActiveResearch {
    pub start_time: i64,
    pub duration: i64,
    /// The player started it here, so its end gives the rank. The host supplies the rank of other
    /// research.
    #[serde(skip)]
    pub gives_rank: bool,
}

impl TalentProgress {
    /// Gives the rank of finished research that the player started.
    pub(super) fn finish_own_research(&mut self, now: i64) {
        let research = self.active_research.as_ref();
        if research.is_some_and(|research| research.gives_rank && research.remaining(now) == 0) {
            self.rank += 1;
            self.active_research = None;
        }
    }
}

impl ActiveResearch {
    pub(super) fn remaining(&self, now: i64) -> i64 {
        let elapsed = now.saturating_sub(self.start_time).max(0);
        self.duration.saturating_sub(elapsed).max(0)
    }
}

#[derive(Default)]
pub(super) struct TalentView {
    pub id: i64,
    pub row: Talent,
    pub progress: TalentProgress,
    pub now: i64,
}

impl TalentView {
    pub fn max_rank(&self) -> i64 {
        self.row.ranks.len() as i64
    }

    pub fn researched(&self) -> bool {
        self.max_rank() > 0 && self.progress.rank >= self.max_rank()
    }

    pub fn is_being_researched(&self) -> bool {
        self.research_times().2 > 0
    }

    pub fn next_rank(&self) -> Option<&Rank> {
        self.row
            .ranks
            .iter()
            .find(|row| row.index == self.progress.rank)
    }

    pub fn current_perk_spell(&self) -> i64 {
        let current_index = self.progress.rank.saturating_sub(1).max(0);
        self.row
            .ranks
            .iter()
            .find(|row| row.index == current_index)
            .map_or(0, |row| row.perk_spell_id)
    }

    pub fn research_times(&self) -> (i64, i64, i64) {
        if let Some(research) = &self.progress.active_research {
            let remaining = research.remaining(self.now);
            if remaining > 0 {
                return (research.duration, research.start_time, remaining);
            }
        }
        (self.next_rank().map_or(0, |rank| rank.duration), 0, 0)
    }
}
