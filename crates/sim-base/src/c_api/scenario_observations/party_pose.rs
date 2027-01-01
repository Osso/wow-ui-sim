use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct PartyPoseInfo {
    #[serde(rename = "partyPoseID")]
    pub party_pose_id: u32,
    #[serde(rename = "mapID")]
    pub map_id: u32,
    #[serde(rename = "widgetSetID")]
    widget_set_id: Option<u32>,
    #[serde(rename = "victoryModelSceneID")]
    victory_model_scene_id: u32,
    #[serde(rename = "defeatModelSceneID")]
    defeat_model_scene_id: u32,
    #[serde(rename = "victorySoundKitID")]
    victory_sound_kit_id: u32,
    #[serde(rename = "defeatSoundKitID")]
    defeat_sound_kit_id: u32,
    ui_texture_kit: Option<String>,
    title_text: Option<String>,
    extra_button_text: Option<String>,
    flags: u32,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct PoseEntry {
    pub info: PartyPoseInfo,
    has_extra_action: bool,
}

#[derive(Debug, Default)]
pub struct PartyPoseState {
    pub catalog: Vec<PoseEntry>,
    pub extra_action_requests: Vec<u32>,
}

impl PartyPoseState {
    pub fn allows_extra_action(&self, id: u32) -> bool {
        self.catalog
            .iter()
            .any(|entry| entry.info.party_pose_id == id && entry.has_extra_action)
    }
}
