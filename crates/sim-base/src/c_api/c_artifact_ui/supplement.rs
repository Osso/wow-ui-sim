use crate::lua_api::sim_substates::ArtifactArtInfo;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, Default, Deserialize)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
pub struct ArtifactObservations {
    pub current_remix: Option<RemixSelection>,
    pub remix_slots: BTreeSet<u32>,
    pub remix_appearances: BTreeMap<u32, RemixAppearance>,
    pub equipped_art: BTreeMap<i32, ArtifactArtInfo>,
    pub respec_costs: BTreeMap<i32, u64>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct RemixSelection {
    pub item: RemixItem,
    pub tree_id: Option<u32>,
    pub spec_index: Option<u32>,
    pub art: RemixArt,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct RemixItem {
    pub item_id: u32,
    pub alt_item_id: Option<u32>,
    pub artifact_appearance_id: u32,
    pub appearance_mod_id: u32,
    pub item_appearance_id: Option<u32>,
    pub alt_item_appearance_id: Option<u32>,
    pub alt_on_top: bool,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct RemixArt {
    texture_kit: String,
    title_name: String,
    #[serde(rename = "uiModelSceneID")]
    ui_model_scene_id: u32,
    #[serde(rename = "spellVisualKitID")]
    spell_visual_kit_id: u32,
}

#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct RemixAppearance {
    pub ui_camera_id: u32,
    pub alt_hand_ui_camera_id: Option<u32>,
}
