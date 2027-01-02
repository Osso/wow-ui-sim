use serde::Deserialize;
use std::collections::{BTreeMap, HashMap};
use std::time::Duration;

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Catalog {
    trees: BTreeMap<i64, Tree>,
    talents: BTreeMap<i64, Talent>,
    #[serde(skip)]
    members: HashMap<i64, Vec<i64>>,
}

impl Catalog {
    pub fn index_members(mut self) -> Self {
        for (&id, row) in &self.talents {
            self.members.entry(row.tree_id).or_default().push(id);
        }
        self
    }

    pub fn tree(&self, id: i64) -> Option<(&Tree, &[i64])> {
        let tree = self.trees.get(&id)?;
        let ids = self.members.get(&id).map_or(&[][..], Vec::as_slice);
        Some((tree, ids))
    }

    /// VERIFIED (clean-room answer 688, Retail 70688): the class has to be equal, and
    /// garrison type 9 always looks for class 0. The order is the UI order.
    /// INFERRED: trees with an equal UI order follow their ID.
    pub fn tree_ids_by_class(&self, garrison_type: i64, class_id: i64) -> Vec<i64> {
        const COVENANT_GARRISON: i64 = 9;
        let class_id = if garrison_type == COVENANT_GARRISON {
            0
        } else {
            class_id
        };
        let mut rows: Vec<_> = self
            .trees
            .iter()
            .filter(|(_, tree)| tree.garrison_type == garrison_type && tree.class_id == class_id)
            .map(|(&id, tree)| (tree.ui_order, id))
            .collect();
        rows.sort_unstable();
        rows.into_iter().map(|(_, id)| id).collect()
    }

    pub fn talent(&self, id: i64) -> Option<&Talent> {
        self.talents.get(&id)
    }
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Tree {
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
    #[serde(default, rename = "classID")]
    pub class_id: i64,
    #[serde(default)]
    pub ui_order: i64,
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Talent {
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
pub struct Ability {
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
pub struct Counter {
    pub name: String,
    pub description: String,
    pub icon: i64,
    pub factor: f64,
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Socket {
    pub socket_type: i64,
    pub socket_subtype: i64,
    #[serde(default)]
    pub misc0: i64,
    #[serde(default)]
    pub misc1: i64,
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Rank {
    pub index: i64,
    #[serde(rename = "perkSpellID")]
    pub perk_spell_id: i64,
    pub duration: i64,
    pub costs: Vec<CurrencyCost>,
    pub gold_cost: i64,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct CurrencyCost {
    pub currency_type: i64,
    pub currency_quantity: i64,
}

#[derive(Clone, Debug, Default)]
pub struct ProgressSnapshot {
    pub observed_at: i64,
    pub clock_elapsed: Duration,
    pub talents: HashMap<i64, TalentProgress>,
}

impl ProgressSnapshot {
    pub fn now(&self, elapsed: Duration) -> i64 {
        let seconds = elapsed.saturating_sub(self.clock_elapsed).as_secs();
        self.observed_at.saturating_add_unsigned(seconds)
    }
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct TalentProgress {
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
pub struct ActiveResearch {
    pub start_time: i64,
    pub duration: i64,
    /// The player started it here, so its end gives the rank. The host supplies the rank of other
    /// research.
    #[serde(skip)]
    pub gives_rank: bool,
}

impl TalentProgress {
    /// Gives the rank of finished research that the player started.
    pub fn finish_own_research(&mut self, now: i64) {
        let research = self.active_research.as_ref();
        if research.is_some_and(|research| research.gives_rank && research.remaining(now) == 0) {
            self.rank += 1;
            self.active_research = None;
        }
    }
}

impl ActiveResearch {
    pub fn remaining(&self, now: i64) -> i64 {
        let elapsed = now.saturating_sub(self.start_time).max(0);
        self.duration.saturating_sub(elapsed).max(0)
    }
}
