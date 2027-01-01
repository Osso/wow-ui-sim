use std::collections::{HashMap, HashSet};

#[derive(Debug, Clone, Default)]
pub struct InventoryCandidates {
    /// INFERRED host adapter: supplied name IDs are one-based; native stored
    /// identifier numbering is not established by R88k.1. Empty by default.
    pub slot_names: HashMap<String, u32>,
    pub carried_enabled: bool,
    pub carried_count: u32,
    /// Supplied native predicate: GUID kind is nonzero, not arbitrary GUID bytes.
    pub interaction_guid_nonzero: bool,
    /// Slots having both selected item and required record for transmog mode.
    pub transmog_ready_slots: HashSet<u32>,
    /// Accepted candidates supplied by the host, keyed by requested internal slot
    /// and mode. The partially known native eligibility predicate stays UNKNOWN.
    pub accepted: HashMap<(u32, bool), Vec<InventoryCandidate>>,
}

#[derive(Debug, Clone)]
pub struct InventoryCandidate {
    pub location: CandidateLocation,
    /// None is the verified selected-builder no-text result (key removal).
    pub link: Option<String>,
}

#[derive(Debug, Clone, Copy)]
pub enum CandidateLocation {
    Equipment(u32),
    Carried(u32),
    Container { id: u32, slot: u32 },
}

impl InventoryCandidates {
    pub fn key(&self, location: CandidateLocation, transmog: bool) -> Option<u64> {
        let packed = match location {
            CandidateLocation::Equipment(slot) if slot < 19 => 1048576 + u64::from(slot),
            CandidateLocation::Carried(slot)
                if self.carried_enabled && slot >= 35 && slot - 35 < self.carried_count =>
            {
                3145728 + u64::from(slot - 35)
            }
            CandidateLocation::Container { id, slot } if id < 4 => {
                3145728 + u64::from(id + 1) * 256 + u64::from(slot)
            }
            CandidateLocation::Container { id, slot }
                if (5..=10).contains(&id) && (self.interaction_guid_nonzero || transmog) =>
            {
                6291456 + u64::from(id - 4) * 256 + u64::from(slot)
            }
            _ => return None,
        };
        Some(packed + 1)
    }
}
