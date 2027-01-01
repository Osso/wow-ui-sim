use serde::Deserialize;
use std::collections::HashMap;

#[derive(Debug, Default, Deserialize)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
pub struct MatchReadings {
    pub team_names: Vec<String>,
    pub dampening_percent: f64,
    pub unit_colors: HashMap<String, [f64; 4]>,
    pub crowd_control: HashMap<String, CrowdControl>,
}

#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct CrowdControl {
    pub spell_id: u32,
    pub expiration: f64,
    pub duration: f64,
}
