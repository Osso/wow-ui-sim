/// Wrath starts in its last season, INFERRED: 3.3.5 ended with season 8.
pub(crate) const INITIAL_SEASON: u32 = if cfg!(feature = "client-wrath") { 8 } else { 0 };
