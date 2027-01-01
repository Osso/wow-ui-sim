#[derive(Debug, Default, serde::Deserialize)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
pub struct PvpProgress {
    pub arena_skirmish_won_today: bool,
    pub training_arena_won_today: bool,
    pub training_bg_won_today: bool,
    pub active_match_registered: bool,
    pub war_mode_enabled: bool,
    pub weekly_reward_achieved: bool,
    pub last_week_reward_achieved: bool,
    pub last_week_reward_claimed: bool,
    pub tier_max_from_wins: u32,
    pub solo_rbg_brawl_min_item_level: u32,
}
