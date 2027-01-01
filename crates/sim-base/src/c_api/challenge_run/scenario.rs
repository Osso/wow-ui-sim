use crate::lua_api::state::SimState;
const FAILED_FLAG_INDEX: usize = 1;

/// The pinned 14-field record; numeric/boolean defaults come from the declaration.
#[derive(Debug, Clone)]
pub struct Criterion {
    pub description: String,
    pub quantity_string: String,
    pub numbers: [f64; 8],
    pub flags: [bool; 4],
}

/// A step has failed when one of its criteria has (clean room answer 347, part 1b).
pub fn step_failed(sim: &SimState, step_id: i32) -> bool {
    let criteria = sim.challenge_run.criteria.get(&step_id);
    criteria.is_some_and(|rows| rows.iter().any(|row| row.flags[FAILED_FLAG_INDEX]))
}
