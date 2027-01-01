//! Generate a small profile cache from an authenticated UIDungeonScoreRarity DB2.
use serde::Serialize;

#[derive(Serialize)]
pub struct Cache {
    pub schema: u32,
    pub profile: String,
    pub build: String,
    pub layout_hash: String,
    pub rows: Vec<std::collections::BTreeMap<String, serde_json::Value>>,
}
