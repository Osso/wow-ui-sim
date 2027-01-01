//! WM97 DQ8 weekly reward tooltip. Behavior evidence is Retail 70688; the entry
//! data is host-supplied because the native population and invalidation paths are
//! UNKNOWN. Ready, occupancy and descriptor presence stay separate inputs.

use crate::c_api::item_descriptor::ItemDescriptor;
use std::collections::HashMap;

#[derive(Debug, Clone, Default)]
pub struct WeeklyRewards {
    /// Ready state is independent of entry occupancy.
    pub ready: bool,
    /// Occupied entries that carry a descriptor, keyed by the exact 64-bit key.
    pub entries: HashMap<u64, WeeklyRewardEntry>,
}

#[derive(Debug, Clone)]
pub struct WeeklyRewardEntry {
    pub descriptor: ItemDescriptor,
    pub link: String,
}
