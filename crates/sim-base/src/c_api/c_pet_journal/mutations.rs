#[cfg(any(feature = "client-wowforever", feature = "retail-12-1-5"))]
use crate::lua_api::state_types::PetData;

// Blizzard_PetCollection.lua:2 declares MAX_ACTIVE_PETS = 3.
#[cfg(feature = "retail-12-1-5")]
pub const LOADOUT_SIZE: usize = 3;

#[derive(Debug, Clone, Default)]
#[cfg(feature = "retail-12-1-5")]
pub struct PetJournalState {
    pub filters: PetFilters,
    pub loadout: [Option<LoadoutPet>; LOADOUT_SIZE],
    pub sort_parameter: i32,
    pub retired_ids: std::collections::HashSet<String>,
}

#[cfg(feature = "retail-12-1-5")]
pub const ABILITY_SLOT_COUNT: usize = 3;

#[derive(Debug, Clone)]
#[cfg(feature = "retail-12-1-5")]
pub struct LoadoutPet {
    pub id: String,
    pub abilities: [u32; ABILITY_SLOT_COUNT],
}

// LE_PET_JOURNAL_FILTER_* from enum_data/missing_constants.lua:1312–1315.
// The default exposes the complete stock journal; the native defaults are unknown.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg(feature = "retail-12-1-5")]
pub struct PetFilters {
    pub collection: [bool; 4],
    pub families: [bool; 10],
    pub sources: [bool; 10],
}

#[cfg(feature = "retail-12-1-5")]
impl Default for PetFilters {
    fn default() -> Self {
        Self {
            collection: [true; 4],
            families: [true; 10],
            sources: [true; 10],
        }
    }
}

#[cfg(feature = "retail-12-1-5")]
impl PetFilters {
    pub(super) fn includes(&self, pet: &PetData) -> bool {
        let collection_filter = if pet.is_collected { 0 } else { 1 };
        let battle_filter = if pet.quality > 0 { 2 } else { 3 };
        self.collection[collection_filter]
            && self.collection[battle_filter]
            && selected(&self.families, pet.pet_type_index())
            && pet.source_index.map_or_else(
                || self.sources.iter().any(|flag| *flag),
                |index| selected(&self.sources, index),
            )
    }
}

// VERIFIED R88h218: the selected Classic dropdown (Blizzard_PetCollection.lua
// 89–109, 710–723) enables both ownership categories independently by default.
#[cfg(feature = "client-wowforever")]
#[derive(Debug, Clone)]
pub struct OwnershipFilters(pub [bool; 2]);

#[cfg(feature = "client-wowforever")]
impl Default for OwnershipFilters {
    fn default() -> Self {
        Self([true; 2])
    }
}

#[cfg(feature = "client-wowforever")]
impl OwnershipFilters {
    pub(super) fn includes(&self, pet: &PetData) -> bool {
        self.0[usize::from(!pet.is_collected)]
    }
}

#[cfg(feature = "retail-12-1-5")]
pub fn selected(flags: &[bool], index: i32) -> bool {
    index
        .checked_sub(1)
        .and_then(|i| flags.get(i as usize))
        .copied()
        .unwrap_or(false)
}
