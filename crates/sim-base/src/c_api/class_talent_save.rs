use crate::lua_api::talent_state::TalentLoadoutState;

/// The ranks of a save request; the simulated server stores them at the next tick.
pub struct PendingSave {
    pub loadout_id: i32,
    pub ranks: TalentLoadoutState,
}
