//! Relic capability of the Classic clients from ChrClasses flags, not equipment.

use sim_input::TargetInfo;
use std::collections::HashMap;

/// Class flag of a relic slot in the ranged position.
pub const RELIC_SLOT_FLAG: u32 = 8;

/// INFERRED: Paladin, Shaman and Druid carry relics in Vanilla content.
#[cfg(vanilla_client_api)]
const RELIC_CLASSES: &[i32] = &[2, 7, 11];
/// Wrath: native Q1 does not establish class mappings, so the flags are host inputs.
/// Mists, INFERRED: it has no relic slot, so no class has the flag.
#[cfg(not(vanilla_client_api))]
const RELIC_CLASSES: &[i32] = &[];

/// Class flags of the client and host inputs.
pub struct RelicSlotState {
    pub class_flags: HashMap<i32, u32>,
    /// Resolved native tokens/complete chains not represented by shared unit state.
    /// Keys are lowercase; snapshots carry player identity and class, not gear.
    pub units: HashMap<String, TargetInfo>,
}

impl Default for RelicSlotState {
    fn default() -> Self {
        Self {
            class_flags: RELIC_CLASSES
                .iter()
                .map(|&class| (class, RELIC_SLOT_FLAG))
                .collect(),
            units: HashMap::new(),
        }
    }
}
