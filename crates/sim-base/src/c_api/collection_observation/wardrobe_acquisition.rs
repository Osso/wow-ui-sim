use std::collections::BTreeMap;

#[derive(Debug, Default, serde::Deserialize)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
pub struct WardrobeAcquisition {
    pub sources: BTreeMap<i64, Acquisition>,
    pub fallback_weapon_source_id: Option<i64>,
}

#[derive(Debug, Clone, Default, serde::Deserialize)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
pub struct Acquisition {
    pub artifact: Option<Artifact>,
    pub paired_source_id: Option<i64>,
    pub holiday: Option<String>,
    pub drops: Option<Vec<Encounter>>,
}

#[derive(Debug, Clone, serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Artifact {
    pub name: String,
    pub hyperlink: String,
}

#[derive(Debug, Clone, serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Encounter {
    pub instance: String,
    pub instance_type: i32,
    pub tiers: Vec<String>,
    pub encounter: String,
    pub difficulties: Vec<String>,
}
