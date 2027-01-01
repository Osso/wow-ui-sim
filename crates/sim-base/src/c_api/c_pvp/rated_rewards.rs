//! INFERRED: rated and brawl reward offers come from the supplied queue reward cache.
//! The pinned PvpInfoDocumentation.lua defines the result tuples and shortage record.

use super::reward_cache::PvpRewardCache;
use std::collections::BTreeMap;

#[derive(Debug, Clone, Default, serde::Deserialize)]
#[serde(default, deny_unknown_fields, rename_all = "camelCase")]
pub struct RatedRewards {
    pub arena: BTreeMap<i32, RewardOffer>,
    pub training_ground_bg: RewardOffer,
    pub training_ground_arena: RewardOffer,
    pub rated_bg: RewardOffer,
    pub solo_shuffle: RewardOffer,
    pub solo_rbg: RewardOffer,
    pub brawls: BTreeMap<i32, BrawlOffer>,
}

#[derive(Debug, Clone, Default, serde::Deserialize)]
#[serde(default, deny_unknown_fields, rename_all = "camelCase")]
pub struct RewardOffer {
    pub reward: PvpRewardCache,
    pub role_shortage: Option<RoleShortage>,
}

#[derive(Debug, Clone, serde::Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct BrawlOffer {
    pub offer: RewardOffer,
    pub has_won: bool,
}

#[derive(Debug, Clone, serde::Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct RoleShortage {
    pub valid_roles: Vec<String>,
    #[serde(rename = "rewardSpellID")]
    pub reward_spell_id: i32,
    #[serde(rename = "rewardItemID")]
    pub reward_item_id: i32,
}
