#[derive(Debug, Clone, Default, serde::Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct TrackingCatalog {
    pub trackables: Vec<Trackable>,
    pub encounters: Vec<Encounter>,
}

#[derive(Debug, Clone, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Trackable {
    #[serde(rename = "trackableID")]
    pub id: i32,
    pub trackable_type: u32,
    pub target_type: u32,
    #[serde(rename = "targetID")]
    pub target_id: i32,
    pub title: String,
    pub objective_text: String,
    pub objective_plain_text: String,
    pub waypoint_text: String,
    #[serde(rename = "mapID")]
    pub map_id: Option<i32>,
    pub waypoints: Vec<Waypoint>,
}

impl Trackable {
    pub fn key(&self) -> (u32, i32) {
        (self.trackable_type, self.id)
    }

    #[cfg(feature = "retail-12-1-5")]
    pub(super) fn scenario_achievement(info: &crate::lua_api::state::AchievementInfo) -> Self {
        // ContentTrackingTypesDocumentation.lua:54,69.
        Self {
            id: info.achievement_id,
            trackable_type: super::actions::ACHIEVEMENT,
            target_type: 2, // ContentTrackingTargetType.Achievement
            target_id: info.achievement_id,
            title: info.name.clone(),
            objective_text: info.description.clone(),
            objective_plain_text: info.description.clone(),
            waypoint_text: String::new(),
            map_id: None,
            waypoints: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Waypoint {
    #[serde(rename = "mapID")]
    pub map_id: i32,
    pub x: f64,
    pub y: f64,
}

#[derive(Debug, Clone, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Encounter {
    #[serde(rename = "targetID")]
    pub target_id: i32,
    pub encounter_name: String,
    #[serde(rename = "journalEncounterID")]
    pub journal_encounter_id: Option<i32>,
    #[serde(rename = "journalInstanceID")]
    pub journal_instance_id: Option<i32>,
    pub instance_name: String,
    pub sub_text: Option<String>,
    #[serde(rename = "difficultyID")]
    pub difficulty_id: Option<i32>,
    #[serde(rename = "lfgDungeonID")]
    pub lfg_dungeon_id: Option<i32>,
    #[serde(rename = "groupFinderActivityID")]
    pub group_finder_activity_id: Option<i32>,
}
