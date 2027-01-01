//! Explicit PvP catalog/eligibility snapshots; queue requests use the existing queue.
pub use super::skirmish::SkirmishInfo;
use sim_data_profile::battleground_row::BattlegroundRow;
use sim_data_profile::battlegrounds::BATTLEGROUNDS;
use std::collections::BTreeMap;

/// `BattlemasterList` row of the random queue. Only Mists and Wrath list it.
const RANDOM_BATTLEGROUND: u32 = 32;

#[derive(Debug, Clone, Default)]
pub struct BattlegroundInfo {
    pub name: String,
    pub icon: Option<u32>,
    pub game_type: String,
    pub short_description: String,
    pub long_description: String,
    pub map_description: String,
    pub max_players: u32,
    pub battleground_id: Option<u32>,
    pub lfg_dungeon_id: Option<u32>,
    pub map_id: Option<u32>,
    pub is_holiday: bool,
    pub is_random: bool,
    pub can_enter: bool,
    /// Lowest and highest level of each bracket that can enter; `None` has no limit.
    pub entry_levels: Option<&'static [(i32, i32)]>,
    pub is_training_ground: bool,
}

impl BattlegroundInfo {
    fn from_table(row: &BattlegroundRow) -> Self {
        Self {
            name: row.name.into(),
            icon: Some(row.icon),
            game_type: row.game_type.into(),
            short_description: row.short_description.into(),
            long_description: row.long_description.into(),
            max_players: row.max_players,
            battleground_id: Some(row.id),
            map_id: Some(row.map_id),
            entry_levels: Some(row.entry_levels),
            is_random: row.id == RANDOM_BATTLEGROUND,
            can_enter: true,
            ..Default::default()
        }
    }

    fn for_level(mut self, level: i32) -> Self {
        self.can_enter &= self.entry_levels.is_none_or(|brackets| {
            brackets
                .iter()
                .any(|&(low, high)| (low..=high).contains(&level))
        });
        self
    }
}

/// INFERRED mapping from a local UI declaration; native field mapping is unknown.
#[derive(Debug, Clone, Default)]
pub struct HonorRewardInfo {
    pub honor_level_name: String,
    pub badge_file_data_id: u32,
    pub achievement_rewarded_id: u32,
}

/// INFERRED empty/disabled defaults; no reward records are fabricated. `shipped` adds the
/// battlegrounds of the client tables.
#[derive(Debug, Default)]
pub struct PvpCatalog {
    /// Host-supplied reward rows keyed by honor level; empty by default.
    pub honor_rewards: BTreeMap<i32, HonorRewardInfo>,
    /// The source of `GetNumBattlegroundTypes` and both forms of `GetBattlegroundInfo`.
    pub battlegrounds: Vec<BattlegroundInfo>,
    pub skirmishes: BTreeMap<i32, SkirmishInfo>,
    pub training_enabled: bool,
    pub training_eligible: bool,
    pub training_failure_reason: String,
    pub rated_eligible: bool,
    pub rated_failure_reason: String,
    pub match_completed: bool,
    pub rated_season: super::rated_season::RatedSeason,
}

impl PvpCatalog {
    pub(crate) fn shipped() -> Self {
        Self {
            battlegrounds: BATTLEGROUNDS
                .iter()
                .map(BattlegroundInfo::from_table)
                .collect(),
            ..Default::default()
        }
    }

    /// The list row (from zero) as a player of this level sees it.
    pub fn battleground(&self, row: usize, level: i32) -> Option<BattlegroundInfo> {
        Some(self.battlegrounds.get(row)?.clone().for_level(level))
    }
}
