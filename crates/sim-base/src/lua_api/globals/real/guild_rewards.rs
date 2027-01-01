use serde::Deserialize;

#[derive(Clone, Copy, Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct GuildReward {
    #[serde(rename = "itemID")]
    pub item_id: u32,
    #[serde(rename = "achievementID", default)]
    pub achievement_id: u32,
    pub reputation_rank: u8,
    pub price: u32,
}
