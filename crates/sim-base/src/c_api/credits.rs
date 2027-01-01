use std::collections::HashMap;

#[derive(Clone, Debug, Default)]
pub struct CreditsRow {
    pub is_default: bool,
    pub credits_file_id: u32,
    pub key_art: String,
    pub background: String,
    pub name: String,
    pub logo: u32,
    pub sound_kit: Option<u32>,
}
#[derive(Clone, Debug, Default)]
pub struct CreditsState {
    /// Explicit host order, not a reconstructed native row order/fresh catalog.
    pub rows: Vec<CreditsRow>,
    pub texts: HashMap<i32, String>,
}
