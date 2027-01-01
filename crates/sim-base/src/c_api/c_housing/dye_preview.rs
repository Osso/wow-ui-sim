#[derive(Clone, Debug, PartialEq, Eq, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PreviewDye {
    #[serde(rename = "dyeSlotID")]
    pub slot_id: u32,
    #[serde(rename = "dyeColorID")]
    pub color_id: u32,
}

/// The dyes that a commit sends to the housing service.
#[derive(Clone, Debug)]
pub struct SavedDyes {
    pub decor_guid: String,
    pub dyes: Vec<PreviewDye>,
}
