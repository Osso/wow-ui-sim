use serde::Deserialize;

#[derive(Debug, Default, Deserialize)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
pub struct VaultSeason {
    pub current_period: Option<u32>,
    pub reward_period: Option<u32>,
    pub vault_access: bool,
    pub claimable_reward_ids: Vec<u32>,
    #[serde(skip)]
    pub last_claim_request: Option<u32>,
    #[serde(skip)]
    pub interacting: bool,
    pub retirement: Retirement,
    pub dungeon_runs: DungeonRuns,
    pub tiers: Vec<Tier>,
    pub encounters: Vec<ActivityEncounters>,
    pub examples: Vec<ExampleLinks>,
}

impl VaultSeason {
    /// INFERRED scenario catalogue from the selected 70688 activity-tier CSV rows.
    #[cfg(feature = "client-retail")]
    pub(crate) fn seed_dungeon_tiers(&mut self) {
        self.tiers = [(254, 2), (255, 23), (256, 8)]
            .into_iter()
            .map(|(id, difficulty_id)| Tier {
                id,
                difficulty_id,
                levels: Vec::new(),
            })
            .collect();
    }
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Retirement {
    #[default]
    None,
    Warning,
    FinalWeek,
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct DungeonRuns {
    pub heroic: i32,
    pub mythic: i32,
    pub mythic_plus: i32,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Tier {
    pub id: u32,
    pub difficulty_id: u32,
    pub levels: Vec<RewardLevel>,
}

#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct RewardLevel {
    pub level: u32,
    pub item_level: u32,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ActivityEncounters {
    pub activity_type: u32,
    pub index: u32,
    pub encounters: Vec<Encounter>,
}

#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Encounter {
    pub encounter_id: u32,
    pub best_difficulty: u32,
    pub ui_order: u32,
    pub instance_id: u32,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ExampleLinks {
    pub id: u32,
    pub hyperlink: String,
    pub upgrade_hyperlink: String,
}
