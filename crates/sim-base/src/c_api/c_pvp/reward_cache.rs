#[derive(Debug, Clone, Default, serde::Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct PvpRewardCache {
    pub honor: i64,
    pub experience: i64,
    pub items: Vec<PvpRewardItem>,
    pub currencies: Vec<PvpRewardCurrency>,
}

#[derive(Debug, Clone, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PvpRewardItem {
    pub id: i64,
    pub name: String,
    pub texture: i64,
    pub quantity: i64,
}

#[derive(Debug, Clone, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PvpRewardCurrency {
    pub id: i64,
    pub quantity: i64,
}

#[derive(Debug, Clone, Default)]
pub struct PvpRewardCaches {
    pub random_bg: PvpRewardCache,
    #[cfg(classic_client_api)]
    pub random_bg_loss: PvpRewardCache,
    #[cfg(classic_client_api)]
    pub holiday_bg: PvpRewardCache,
    #[cfg(classic_client_api)]
    pub holiday_bg_loss: PvpRewardCache,
    pub arena_skirmish: PvpRewardCache,
    pub random_epic_bg: PvpRewardCache,
    pub rated: super::rated_rewards::RatedRewards,
}
