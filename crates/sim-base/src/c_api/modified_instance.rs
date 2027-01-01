//! Supplied snapshots of modified instances. No active affix schedule is assumed.

#[derive(Debug, Default, Clone)]
pub struct ModifiedInstanceInfo {
    pub lfr_item_level: Option<u32>,
    pub normal_item_level: Option<u32>,
    pub heroic_item_level: Option<u32>,
    pub mythic_item_level: Option<u32>,
    pub ui_texture_kit: String,
    pub description: String,
}
