//! Data-only transmog collection and appearance records.

#[derive(Debug, Clone)]
pub(crate) struct ItemTransmogInfo {
    pub appearance_id: i32,
    pub secondary_appearance_id: i32,
    pub illusion_id: i32,
}

/// Explicit host-supplied illusion row; no native catalog or category mapping.
#[derive(Debug, Clone, PartialEq)]
pub struct IllusionInfo {
    /// TransmogCollectionType selector input; not a returned record field.
    pub category: u32,
    /// Documented nonnullable TransmogIllusionInfo.visualID (number).
    pub visual_id: u32,
    /// Documented nonnullable TransmogIllusionInfo.sourceID (number).
    pub source_id: u32,
    /// Documented nonnullable TransmogIllusionInfo.icon (fileID).
    pub icon: u32,
    /// Documented nonnullable TransmogIllusionInfo.isCollected (bool).
    pub is_collected: bool,
    /// Documented nonnullable TransmogIllusionInfo.isUsable (bool).
    pub is_usable: bool,
    /// Documented nonnullable TransmogIllusionInfo.isHideVisual (bool).
    pub is_hide_visual: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AppearanceSourceInfo {
    pub category: i32,
    pub item_appearance_id: i64,
    pub can_have_illusion: bool,
    pub icon: i64,
    pub is_collected: bool,
    pub item_link: String,
    pub transmoglink: String,
    pub source_type: Option<i32>,
    pub item_subclass: i32,
    pub ignore_model_attachment_checks_for_illusion: bool,
}
