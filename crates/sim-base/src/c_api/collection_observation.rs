//! Host-supplied collection facts behind the wardrobe and journal queries.
pub mod collection_illusion;
pub mod collection_source;
pub mod wardrobe_acquisition;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, Default, serde::Deserialize)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
pub struct CollectionObservation {
    pub equipped_artifact_relic_item_ids: BTreeSet<u32>,
    pub favorite_appearance_ids: BTreeSet<u32>,
    pub account_collectable_sources: BTreeSet<i64>,
    pub appearance_details: BTreeMap<i64, collection_source::AppearanceDetails>,
    pub illusion_strings: BTreeMap<i64, collection_illusion::IllusionStrings>,
    pub pet_creatures: BTreeMap<u32, PetCreature>,
    pub wardrobe_acquisition: wardrobe_acquisition::WardrobeAcquisition,
}

impl CollectionObservation {
    pub fn supplied_source_is_known(&self, id: i64) -> Option<bool> {
        self.appearance_details
            .get(&id)
            .map(|details| details.source_is_known)
    }
}

#[derive(Debug, serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct PetCreature {
    pub species_id: u32,
    pub max_allowed: u32,
}
