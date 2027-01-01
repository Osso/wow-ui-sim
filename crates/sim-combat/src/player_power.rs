//! The spell power of the player. The Lua functions and the spell texts use the same values
//! (VERIFIED for the client, clean room answer 355, 1b and 1c).

use crate::lua_api::state::{PlayerState, SimState};
pub use sim_base::player_power::Hand;
pub use sim_base::player_power::MELEE;
pub use sim_base::player_power::RANGED;
pub use sim_base::player_power::best_spell_power;
pub use sim_base::player_power::effective_attack_power;
pub use sim_base::player_power::healing_power;
pub use sim_base::player_power::spell_power;
pub use sim_base::player_power::unit_attack_power;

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
