use std::collections::BTreeMap;

#[derive(Debug, Default, serde::Deserialize)]
#[serde(default, deny_unknown_fields, rename_all = "camelCase")]
pub struct RatedSeason {
    pub display_season: u32,
    pub solo_shuffle_min_item_level: u32,
    pub solo_rbg_min_item_level: u32,
    pub reward_achievement_id: Option<u32>,
    pub best_tier_id: u32,
    pub tiers: BTreeMap<u32, Tier>,
    pub reward_levels: BTreeMap<u32, RewardLevels>,
}

#[derive(Debug, Clone, serde::Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct Tier {
    pub bracket: u32,
    pub name: String,
    pub descend_rating: u32,
    pub ascend_rating: u32,
    pub descend_tier: u32,
    pub ascend_tier: u32,
    pub pvp_tier_enum: u32,
    pub tier_icon_id: u32,
}

#[derive(Debug, Clone, Copy, Default, serde::Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct RewardLevels {
    pub activity_item_level: u32,
    pub weekly_item_level: u32,
}
