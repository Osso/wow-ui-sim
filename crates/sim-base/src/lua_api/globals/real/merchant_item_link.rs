use std::collections::{HashMap, HashSet};

#[derive(Debug, Clone, Default)]
pub struct MerchantLinks {
    /// Explicit failed availability/predicate inputs, neutral when absent.
    pub unavailable: bool,
    pub rejected_slots: HashSet<usize>,
    /// The existing list is a host-supplied selected offer ordering. Native raw
    /// storage filtering/renumbering writers remain UNKNOWN, not simulated.
    /// Overrides of the item path for slots in the existing merchant list.
    pub offers: HashMap<usize, MerchantLinkOffer>,
}

#[derive(Debug, Clone)]
pub enum MerchantLinkOffer {
    /// None means the selected builder produced no text (one nil).
    /// Some fields contain the host's raw positional payload, not guessed names.
    Item {
        fields: Option<Vec<i64>>,
    },
    Currency {
        record: Option<MerchantNamedLink>,
    },
    Spell {
        record: Option<MerchantNamedLink>,
    },
    /// The second spell route requires a resolved offer record first.
    ResolvedSpell {
        record: Option<MerchantNamedLink>,
    },
    Unsupported,
    Missing,
}

#[derive(Debug, Clone)]
pub struct MerchantNamedLink {
    pub id: i32,
    pub second: i32,
    /// Currency uses a named color token, spell uses an ARGB string.
    pub color: String,
    /// None represents a selected builder with no text; not a missing record.
    pub label: Option<String>,
}
