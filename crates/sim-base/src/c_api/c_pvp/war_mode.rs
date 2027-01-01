pub use crate::lua_api::state_types::data::pvp_fields::WarModeState;

pub const TALENT_UNLOCK_LEVEL: i32 = 20;

impl Default for WarModeState {
    fn default() -> Self {
        Self {
            desired: false,
            active: false,
            toggle_area: false,
            // Preserve the existing simulator reward getter's 10-percent baseline.
            // This is compatibility policy, not a native reward/default claim.
            reward_bonus: 10.0,
        }
    }
}
