//! Owned custom-set storage; native validation and persistence are not modeled.
// C_TransmogCollection.AreAllCollectionTypeFiltersChecked: TransmogItemsDocumentation.lua:27.
// C_TransmogCollection.AreAllSourceTypeFiltersChecked: TransmogItemsDocumentation.lua:36.

#[cfg(feature = "retail-12-0-5")]
pub mod illusion_catalog;
mod illusion_info;
pub use illusion_info::IllusionInfo;

pub mod appearance_source_info;
pub use appearance_source_info::AppearanceSourceInfo;

use std::collections::BTreeMap;

#[derive(Debug)]
pub struct CustomSets {
    pub max_sets: usize,
    pub last_id: i32,
    pub records: BTreeMap<i32, CustomSet>,
}

impl Default for CustomSets {
    fn default() -> Self {
        // INFERRED local capacity, not a verified native limit.
        Self {
            max_sets: 30,
            last_id: 0,
            records: BTreeMap::new(),
        }
    }
}

#[derive(Debug, Clone)]
pub struct CustomSet {
    pub name: String,
    pub icon: i32,
    pub items: Vec<ItemTransmogInfo>,
}

pub(crate) use crate::lua_api::state_types::data::transmog_collection_types::ItemTransmogInfo;
