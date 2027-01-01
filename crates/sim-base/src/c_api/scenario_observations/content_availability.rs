#[derive(Debug, Default, serde::Deserialize)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
pub struct ContentAvailability {
    pub club_finder_shown: bool,
    pub reservoir_accessible: bool,
    pub anima_deposit_allowed: bool,
    pub sanctum_type: Option<u32>,
    pub invasions_in_player_area: bool,
    pub immersive_interaction_active: bool,
    pub raid_lock_extension_enabled: bool,
    #[cfg(modern_retail_api)]
    pub raid_lock_extension_supported: bool,
    pub available_campaign_ids: Vec<u32>,
    pub default_order_skill_line_id: Option<u32>,
    pub delve_season_affix_spell_ids: Vec<u32>,
    pub delve_season_faction_id: u32,
    pub club_finder_focus_flags: std::collections::BTreeSet<u32>,
    pub pvp_allowed: bool,
    pub pvp_failure_reason: String,
}
