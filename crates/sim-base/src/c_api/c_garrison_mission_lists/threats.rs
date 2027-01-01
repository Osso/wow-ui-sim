use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Clone, Debug, Default)]
pub struct ThreatInputs {
    pub missions: HashMap<u32, MissionThreats>,
    pub player_garrison_type: Option<u32>,
}

#[derive(Clone, Debug, Deserialize, Default)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct MissionThreats {
    pub enemies: Vec<MissionEnemy>,
    pub bonus_mechanic_ids: Vec<u32>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct MissionEnemy {
    mechanics: Vec<MissionMechanic>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct MissionMechanic {
    #[serde(rename = "mechanicTypeID")]
    mechanic_type_id: u32,
    icon: u32,
    name: String,
    factor: f64,
    description: String,
}
