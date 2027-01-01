use std::collections::{HashMap, HashSet};

#[derive(Debug, Clone, Default)]
pub struct PurchaseInputs {
    /// By the identity of the owned item, not its template ID.
    pub records: HashMap<u64, PurchaseRecord>,
    pub excluded_identity: Option<u64>,
    /// Supplied classification of an owned item, not its template or bag slot.
    pub battle_pay: HashSet<u64>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PurchaseRecord {
    pub money: u64,
    /// Second of the simulator clock.
    pub purchased_at: i64,
    /// Paid items: item ID and count, both above 0.
    pub items: Vec<(u32, u32)>,
    /// Paid currencies: currency ID and stored amount, both above 0.
    pub currencies: Vec<(u32, u32)>,
    /// Each pair is the native modification value and its supplied flags check.
    /// The unknown item-flags predicate/writer is not reconstructed.
    pub modifications: [(i64, bool); 4],
}
