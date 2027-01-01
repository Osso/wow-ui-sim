use crate::lua_api::SimState;

/// `$pri` names the primary stat, not its amount (answer 461). A spell ID before it has no effect.
/// `LE_UNIT_STAT` of the specialization, or of the class without one.
pub fn primary_stat(sim: &SimState) -> u32 {
    match super::conditions::active_specialization(sim) {
        Some(spec) => spec.primary_stat,
        // ChrClasses.PrimaryStatPriority on Retail and PTR, converted to LE_UNIT_STAT.
        None => match sim.player.class_index {
            1 | 2 | 6 | 14 | 15 => 1,
            3 | 4 | 10 | 12 => 2,
            _ => 4,
        },
    }
}
