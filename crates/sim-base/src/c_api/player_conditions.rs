//! Player conditions that several `C_*` namespaces test.

use crate::lua_api::SimState;

/// The player condition sets 34 (cooldown viewer), 35 (Assisted Combat) and 36 (damage meter) of Retail and PTR.
/// VERIFIED rows: each needs level 10. The text is that of the failed condition.
pub fn requires_level_10(sim: &SimState) -> (bool, &'static str) {
    match sim.player.level {
        _ if !sim.player.present => (false, ""),
        ..10 => (false, "Requires level 10"),
        _ => (true, ""),
    }
}
