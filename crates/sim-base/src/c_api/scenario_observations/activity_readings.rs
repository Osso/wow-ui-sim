#[derive(Debug, Default, serde::Deserialize)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
pub struct ActivityReadings {
    pub arena_currency_limit: f64,
    pub barber_preview_cost: f64,
    pub challenge_start_time: f64,
    pub pvp_match_bracket: f64,
    pub pvp_match_duration: f64,
    pub guild_reputation_expiration: Option<f64>,
    pub draw_minimap_ground_textures: Option<bool>,
    pub force_minimap_ground_textures: bool,
    pub at_stable_master: bool,
}
