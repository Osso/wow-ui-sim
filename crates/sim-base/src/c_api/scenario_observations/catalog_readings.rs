use std::collections::BTreeMap;

#[derive(Debug, Default, serde::Deserialize)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
pub struct CatalogReadings {
    pub artifact_relic_lock_reasons: BTreeMap<u32, String>,
    pub club_finder_posting_ids: BTreeMap<String, f64>,
    pub combined_gamepad_device_id: f64,
    pub inspect_item_levels: BTreeMap<String, f64>,
}
