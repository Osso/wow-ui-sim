pub mod spirit_healer;
use crate::lua_api::SimState;
use std::time::Instant;

#[derive(Debug, Default)]
pub struct DeathReleaseState {
    pub is_ghost: bool,
    pub corpse_recovery_until: Option<Instant>,
    /// Attributes of the pending resurrect offer (`pending_resurrect`).
    pub offer_has_sickness: bool,
    pub offer_has_timer: bool,
    pub res_sickness_duration: Option<String>,
    /// Next area spirit healer wave while the player is in a healer's range.
    pub area_heal_wave: Option<Instant>,
    pub area_heal_queued: bool,
    pub cemetery_selection_available: bool,
    pub cemetery_preference: u32,
    #[cfg(feature = "client-wowforever")]
    pub port_destination: Option<crate::c_api::c_map::PlayerWorldPosition>,
    /// Supplied destination within the active map's normalized space.
    #[cfg(feature = "retail-12-1-5")]
    pub port_map_destination: Option<(f64, f64)>,
    #[cfg(not(feature = "client-wrath"))]
    pub map_graveyards:
        std::collections::HashMap<u32, Vec<crate::c_api::c_death_info::graveyards::Graveyard>>,
}

/// Resurrection or corpse recovery ends ghost form; true when the player was a ghost.
pub(crate) fn leave_ghost_form(sim: &mut SimState) -> bool {
    std::mem::take(&mut sim.death_release.is_ghost)
}
