//! Bounded Camelot stable reads. Scenario defaults are simulator guesses, not native observations.

use std::collections::BTreeMap;

/// Supplied server records and best-guess, native UNKNOWN cost rows.
#[derive(Debug, Clone)]
pub struct StableReadState {
    pub owned_slots: u8,
    pub slot_costs: BTreeMap<u32, u64>,
    pub pets: BTreeMap<u32, PetInfo>,
}

impl StableReadState {
    // INFERRED: only the occupied current slot belongs to the Camelot active list.
    pub fn active_pet(&self) -> Option<&PetInfo> {
        self.pets
            .get(&CURRENT_PET_SLOT)
            .filter(|pet| pet.native_record_id != 0 && pet.native_flags & STABLED_RECORD_FLAG == 0)
    }
}

impl Default for StableReadState {
    fn default() -> Self {
        // Explicit empty, fully-unlocked scenario; capacity alone does not imply ownership.
        Self {
            owned_slots: 2,
            slot_costs: BTreeMap::new(),
            pets: BTreeMap::new(),
        }
    }
}

/// Cached Forever StableInfoDocumentation PetInfo fields; slotID comes from the map key.
#[derive(Debug, Clone)]
pub struct PetInfo {
    pub native_record_id: u32,
    pub native_flags: u8,
    pub icon: u32,
    pub name: String,
    pub level: u32,
    pub family_name: String,
    pub specialization: String,
    pub pet_type: String,
    pub pet_abilities: Vec<u32>,
    pub spec_abilities: Vec<u32>,
    pub display_id: u32,
    pub is_favorite: bool,
    pub is_exotic: bool,
    pub ui_model_scene_id: u32,
    pub pet_number: u32,
    pub creature_id: u32,
    pub spec_id: u32,
    pub loyalty_level: u32,
    pub loyalty_name: String,
    pub happiness_level: u32,
    pub experience: u32,
    pub experience_needed: u32,
}
pub const CURRENT_PET_SLOT: u32 = 1;
pub const STABLED_RECORD_FLAG: u8 = 2;
