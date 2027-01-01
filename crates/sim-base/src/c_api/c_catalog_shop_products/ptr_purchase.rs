use std::collections::BTreeSet;

/// The currency codes that the shop UI asked for.
#[derive(Clone, Debug, Default)]
pub struct BalanceRequests {
    pub requested: BTreeSet<String>,
    pub received: BTreeSet<String>,
    pub waiting: Vec<String>,
}
