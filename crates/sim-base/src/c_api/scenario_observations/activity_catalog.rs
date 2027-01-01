use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, Default, serde::Deserialize)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
pub struct ActivityCatalog {
    pub cancelable_auction_ids: BTreeSet<i32>,
    pub mythic_reward_levels: BTreeMap<u32, RewardLevels>,
    pub mythic_reward_increases: BTreeMap<u32, RewardIncrease>,
    pub jailers_tower_type_names: BTreeMap<u32, String>,
    pub level_up_dungeons: BTreeMap<u32, Vec<u32>>,
    pub level_up_raids: BTreeMap<u32, Vec<u32>>,
    pub unlocked_dungeons: BTreeMap<u32, Vec<u32>>,
    pub unlocked_raids: BTreeMap<u32, Vec<u32>>,
}

impl ActivityCatalog {
    /// The weekly item level of a keystone level, then the item level and the keystone level of the
    /// next step; 0 without a row.
    pub fn weekly_chest(&self, level: u32) -> [u32; 3] {
        let reward = self.mythic_reward_levels.get(&level).map(|row| row.weekly);
        let next = self.mythic_reward_increases.get(&level);
        let item_level = next.and_then(|row| row.item_level);
        let next_level = next.and_then(|row| row.next_level);
        [reward, item_level, next_level].map(Option::unwrap_or_default)
    }
}

#[derive(Debug, Clone, Default, serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct RewardLevels {
    pub weekly: u32,
    pub end_of_run: u32,
}

#[derive(Debug, Clone, serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct RewardIncrease {
    pub next_level: Option<u32>,
    pub item_level: Option<u32>,
}
