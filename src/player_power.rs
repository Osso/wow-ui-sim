//! The spell power of the player. The Lua functions and the spell texts use the same values
//! (VERIFIED for the client, clean room answer 355, 1b and 1c).

use crate::lua_api::state::{PlayerState, SimState};

/// The number of the physical school in `GetSpellBonusDamage(school)`.
const PHYSICAL_SCHOOL: u32 = 1;

/// Defense types of a spell.
pub const MELEE: u32 = 2;
pub const RANGED: u32 = 3;

/// The value of `GetSpellBonusDamage(school)`. Intellect is the only source of spell power in the
/// simulator. VERIFIED (answer 360, a): the client reads the field of the physical school too. The
/// server sets that field; 0 is the default of the simulator.
pub fn spell_power(player: &PlayerState, school: u32) -> f64 {
    if school == PHYSICAL_SCHOOL {
        0.0
    } else {
        player.stats.intellect
    }
}

/// The value of `GetPetSpellBonusDamage()`: the supplied one. INFERRED: without it, a pet of Retail and PTR has the spell
/// power of its owner. The part that a pet of the other clients gets is UNKNOWN, so it has 0.
pub fn pet_spell_power(sim: &SimState) -> f64 {
    const FIRE_SCHOOL: u32 = 3;
    let follows_owner = cfg!(feature = "retail-12-1-5") && sim.pet.is_present();
    sim.pet.spell_bonus_damage.unwrap_or_else(|| {
        if follows_owner {
            spell_power(&sim.player, FIRE_SCHOOL)
        } else {
            0.0
        }
    })
}

/// The value of `GetSpellBonusHealing()`.
pub fn healing_power(player: &PlayerState) -> f64 {
    player.stats.intellect
}

/// The spell power for a spell with the schools of `mask`: the best value, not a sum (answer 355, 1b).
pub fn best_spell_power(player: &PlayerState, mask: u32) -> f64 {
    (0..7)
        .filter(|bit| mask & (1 << bit) != 0)
        .map(|bit| spell_power(player, bit + 1))
        .fold(0.0, f64::max)
}

/// `UnitAttackPower("player")` and `UnitRangedAttackPower("player")` before the cut.
pub fn attack_power(player: &PlayerState) -> f64 {
    player.stats.strength + player.stats.agility + player.level as f64 * 10.0
}

/// The base attack power of `$ap` and `$rap`: without buffs and weapons (VERIFIED on Retail, PTR, Forever and Mists, answer
/// 442, a6). INFERRED: it is the base value of `PlayerEffectiveAttackPower`, and `UnitAttackPower` has the same one.
pub fn base_attack_power(player: &PlayerState, defense_type: u32) -> f64 {
    #[cfg(feature = "explicit-stat-inputs")]
    if let Some(power) = player.effective_attack_power {
        return match defense_type {
            RANGED => power.base_ranged,
            _ => power.base,
        };
    }
    let _ = defense_type;
    unit_attack_power(player)
}

/// The hand whose melee attack power a spell uses.
#[derive(Clone, Copy)]
pub enum Hand {
    Main,
    Off,
}

/// The attack power in a spell text. VERIFIED (answers 360, b and 361): the values of
/// `PlayerEffectiveAttackPower`; the defense type 2 has the melee value of the hand, 3 the ranged value
/// and each other type the larger one. The client does not test for a weapon in the off hand.
pub fn effective_attack_power(player: &PlayerState, defense_type: u32, hand: Hand) -> f64 {
    let (melee, ranged) = melee_and_ranged(player, hand);
    match defense_type {
        MELEE => melee,
        RANGED => ranged,
        _ => melee.max(ranged),
    }
}

/// `UnitAttackPower("player")`: whole and not negative.
pub fn unit_attack_power(player: &PlayerState) -> f64 {
    attack_power(player).max(0.0).trunc()
}

/// A supplied value of the off hand already contains the half (VERIFIED, answer 361). Without supplied
/// values the weapons add no attack power, and the half is rounded (VERIFIED, answer 361, a3).
fn melee_and_ranged(player: &PlayerState, hand: Hand) -> (f64, f64) {
    #[cfg(feature = "explicit-stat-inputs")]
    if let Some(power) = player.effective_attack_power {
        let melee = match hand {
            Hand::Main => power.main_hand,
            Hand::Off => power.off_hand,
        };
        return (melee, power.ranged);
    }
    let power = unit_attack_power(player);
    match hand {
        Hand::Main => (power, power),
        Hand::Off => ((power * 0.5).round(), power),
    }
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
        for (mask, power) in [(1, 0.0), (4, 80.0), (1 | 4, 80.0), (0, 0.0)] {
            assert_eq!(best_spell_power(&player, mask), power, "{mask}");
        }
    }

    #[test]
    fn the_off_hand_has_half_of_the_melee_attack_power() {
        let player = SimState::default().player;
        let unit = unit_attack_power(&player);
        for (defense_type, main, off) in [
            (2, unit, (unit / 2.0).round()),
            (3, unit, unit),
            (0, unit, unit),
        ] {
            assert_eq!(
                effective_attack_power(&player, defense_type, Hand::Main),
                main
            );
            assert_eq!(
                effective_attack_power(&player, defense_type, Hand::Off),
                off
            );
        }
    }

    #[cfg(feature = "explicit-stat-inputs")]
    #[test]
    fn supplied_attack_power_depends_on_the_defense_type_and_the_hand() {
        use crate::lua_api::state::EffectiveAttackPower;
        let mut player = SimState::default().player;
        player.effective_attack_power = Some(EffectiveAttackPower {
            main_hand: 100.0,
            off_hand: 70.0,
            ranged: 90.0,
            base: 0.0,
            base_ranged: 0.0,
        });
        for (defense_type, main, off) in [(2, 100.0, 70.0), (3, 90.0, 90.0), (0, 100.0, 90.0)] {
            assert_eq!(
                effective_attack_power(&player, defense_type, Hand::Main),
                main
            );
            assert_eq!(
                effective_attack_power(&player, defense_type, Hand::Off),
                off
            );
        }
    }
}
