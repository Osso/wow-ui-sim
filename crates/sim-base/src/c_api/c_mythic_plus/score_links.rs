#[derive(Clone, Debug, Default, serde::Deserialize)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
pub struct ScoreLinks {
    pub best_season: Option<SeasonScore>,
    pub maps: Vec<MapScore>,
}

#[derive(Clone, Debug, serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct SeasonScore {
    pub score: f64,
    pub season: u32,
}

#[derive(Clone, Debug, serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct MapScore {
    #[serde(rename = "mapChallengeModeID")]
    pub map_id: u32,
    pub level: u32,
    pub completed_in_time: u32,
    pub dungeon_score: f64,
    pub name: String,
}
