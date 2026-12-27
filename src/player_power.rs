//! The spell power of the player. The Lua functions and the spell texts use the same values
//! (VERIFIED for the client, clean room answer 355, 1b and 1c).

use crate::lua_api::state::PlayerState;

/// The number of the physical school in `GetSpellBonusDamage(school)`.
const PHYSICAL_SCHOOL: u32 = 1;

/// The value of `GetSpellBonusDamage(school)`. Intellect is the only source of spell power in the
/// simulator. INFERRED: it gives no bonus for the physical school. VERIFIED: the stock character
/// sheets of Retail, Mists and Forever read only the schools from 2 on.
pub fn spell_power(player: &PlayerState, school: u32) -> f64 {
    if school == PHYSICAL_SCHOOL {
        0.0
    } else {
        player.stats.intellect
    }
}

/// The value of `GetSpellBonusHealing()`.
pub fn healing_power(player: &PlayerState) -> f64 {
    player.stats.intellect
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lua_api::state::SimState;

    #[test]
    fn only_the_physical_school_has_no_spell_power() {
        let mut player = SimState::default().player;
        player.stats.intellect = 80.0;
        assert_eq!(spell_power(&player, 1), 0.0);
        for school in 2..=7 {
            assert_eq!(spell_power(&player, school), 80.0, "{school}");
        }
        assert_eq!(healing_power(&player), 80.0);
    }
}
