use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Debug, Default)]
pub struct RoomCustomizationState {
    pub themes: BTreeMap<i32, String>,
    pub wallpapers: BTreeMap<i32, Vec<Wallpaper>>,
    pub variants: BTreeSet<(i32, i32)>,
    pub hovered: Option<RoomComponent>,
    pub selected: Option<RoomComponent>,
    pub recent_themes: Vec<i32>,
    pub recent_wallpapers: Vec<i32>,
}

#[derive(Clone, Debug, serde::Deserialize, serde::Serialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct RoomComponent {
    #[serde(rename = "roomGUID")]
    pub room_guid: String,
    #[serde(rename = "type")]
    pub component_type: i32,
    #[serde(rename = "componentID")]
    pub component_id: i32,
    pub can_be_customized: bool,
    pub current_theme_set: Option<i32>,
    pub available_theme_sets: Vec<i32>,
    current_wallpaper: Option<i32>,
    #[serde(rename = "currentRoomComponentTextureRecID")]
    pub current_texture: Option<i32>,
    pub ceiling_type: i32,
    pub(super) door_type: i32,
}

#[derive(Clone, Debug, serde::Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct Wallpaper {
    pub name: String,
    #[serde(rename = "roomComponentTextureRecID")]
    pub record_id: i32,
}
