use std::collections::BTreeMap;

#[derive(Debug, Clone, serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct DungeonInfo {
    pub name: String,
    pub icon_id: u32,
    pub link: Option<String>,
}

#[derive(Debug, Default)]
pub struct LfgDungeonCatalog {
    pub dungeons: BTreeMap<u32, DungeonInfo>,
}
