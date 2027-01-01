#[cfg(feature = "client-wowforever")]
#[derive(Clone, Debug, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SuppliedCategory {
    #[serde(rename = "ID")]
    pub id: i32,
    pub display_name: String,
    #[serde(rename = "defaultUIModelSceneID")]
    pub default_ui_model_scene_id: u32,
}
