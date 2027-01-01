use std::collections::HashSet;

#[derive(Debug, Default)]
pub struct ObliterumState {
    /// Item IDs with the obliteration flag of `ItemSparse`. The host supplies them.
    pub eligible: HashSet<u32>,
    pub pending: Option<PendingItem>,
    /// The owned copy that the running cast destroys. The panel clears the pending item before that.
    pub casting: Option<u64>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct PendingItem {
    pub item_id: u32,
    pub link: String,
    /// The owned copy; an item that the host supplied has none.
    pub identity: Option<u64>,
}
