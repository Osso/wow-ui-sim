#[derive(Debug, Default)]
pub struct OutfitCatalog {
    pub entries: Vec<OutfitEntry>,
}

pub use crate::c_api::outfit_entry::OutfitEntry;
