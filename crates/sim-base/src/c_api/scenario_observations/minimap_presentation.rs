#[derive(Debug, Default, serde::Deserialize)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
pub struct MinimapPresentation {
    pub rotation_ignored: bool,
    pub tracking_battle_pets: bool,
    pub can_track_battle_pets: bool,
    pub quest_poi_world_effect_count: u32,
    /// Supplied native location-to-map result, independent of the hybrid map.
    pub ui_map_id: Option<u32>,
}
