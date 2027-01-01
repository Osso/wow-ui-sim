//! State-backed paragon reputation queries.

use std::collections::HashSet;

/// Seeded paragon payload; presence in `SimState.faction_paragon` marks a faction
/// as paragon. Storage level is explicit state, not derived from reputation.
#[derive(Clone, Debug)]
pub struct FactionParagonInfo {
    pub current_value: i32,
    pub threshold: i32,
    pub reward_quest_id: i32,
    pub has_reward_pending: bool,
    pub too_low_level_for_paragon: bool,
    pub paragon_storage_level: i32,
}

/// INFERRED: IDs with a supplied reward already identify paragon factions.
/// A catalog record may also exist without player reward data. Qualification
/// is the observed result of the player progress check, not a reward flag.
#[derive(Debug, Default)]
pub struct ParagonState {
    pub catalog: HashSet<i64>,
    pub qualified: HashSet<i64>,
}
