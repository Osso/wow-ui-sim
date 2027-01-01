#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RaidLockRow {
    pub map_id: u32,
    pub difficulty_id: u32,
    pub completed_encounter_ids: Vec<u32>,
}

/// Supplied difficulty redirect: lockouts for `difficulty_id` on `map_id`
/// are shared with `redirected_difficulty_id`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DifficultyRedirect {
    pub map_id: u32,
    pub difficulty_id: u32,
    pub redirected_difficulty_id: u32,
}
