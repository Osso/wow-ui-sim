#[derive(Debug, Clone, serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct DifficultyInfoObservation {
    #[serde(rename = "difficultyID")]
    pub difficulty_id: u32,
    pub name: String,
    pub instance_type: String,
    pub is_heroic: bool,
    pub is_challenge_mode: bool,
    pub display_heroic: bool,
    pub display_mythic: bool,
    #[serde(rename = "toggleDifficultyID")]
    pub toggle_difficulty_id: Option<u32>,
    #[serde(rename = "isLFR")]
    pub is_lfr: bool,
    pub min_players: Option<u32>,
    pub max_players: Option<u32>,
    pub is_user_selectable: bool,
    pub is_legacy: Option<bool>,
}
