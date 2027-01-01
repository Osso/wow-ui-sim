//! INFERRED vignette snapshots supplied by the simulator host (R88g6).

use std::collections::BTreeMap;

#[derive(Clone, Debug, Default)]
pub struct VignetteState {
    pub records: BTreeMap<String, VignetteRecord>,
}

impl VignetteState {
    pub fn contains(&self, guid: &str) -> bool {
        self.records.contains_key(guid)
    }
}

#[derive(Clone, Debug)]
pub struct VignetteRecord {
    /// Copies: the records outlive the input tables and the Lua environment.
    pub fields: BTreeMap<String, serde_json::Value>,
    pub map_id: i32,
    pub x: f64,
    pub y: f64,
    pub facing: Option<f64>,
    pub health: Option<f64>,
    pub group_size: Option<(f64, f64)>,
}
