//! Cooldowns of spells, in milliseconds, from the tables of each client
//! (`tools/gen_spell_recovery.py`). Anniversary uses the tables of Era.
//! See `docs/specs/spell-recovery.md`.

use crate::client_profile::{ACTIVE, ClientProfile};
pub use sim_base::spell_recovery::base_cooldown_ms;
#[cfg(all(
    any(
        feature = "client-era",
        feature = "client-anniversary",
        feature = "client-wrath",
        feature = "client-mists"
    ),
    test
))]
pub use sim_base::spell_recovery::category_cooldown_ms;
pub use sim_base::spell_recovery::charge_category_spells;
pub use sim_base::spell_recovery::global_cooldown_ms;

pub mod table;

use table::{row, rows};

/// The category of the spell and its start recovery category; 0 without one.
///
/// The tables hold only the start recovery category of the global cooldown.
pub fn cooldown_categories(spell_id: u32) -> (u32, u32) {
    const GLOBAL_RECOVERY_CATEGORY: u32 = 133;
    let category = row(spell_id).map_or(0, |row| row.category);
    let waits_for_global = global_cooldown_ms(spell_id).is_some();
    (
        category,
        if waits_for_global {
            GLOBAL_RECOVERY_CATEGORY
        } else {
            0
        },
    )
}

/// The time above which haste changes the global cooldown, and the limits of the result.
/// VERIFIED on Retail, Mists and Forever (clean room answer 147, item 2); INFERRED on PTR.
fn haste_limits() -> Option<(f64, f64, f64)> {
    match ACTIVE {
        ClientProfile::Retail | ClientProfile::Ptr => Some((750.0, 750.0, 2000.0)),
        ClientProfile::Mists | ClientProfile::WowForever => Some((1000.0, 1000.0, 1500.0)),
        _ => None,
    }
}

/// `global_cooldown_ms` with the spell haste of the player, in percent.
pub fn hasted_global_cooldown_ms(spell_id: u32, haste_pct: f64) -> Option<f64> {
    let base = f64::from(global_cooldown_ms(spell_id)?);
    let is_hasted = row(spell_id).is_some_and(|row| row.is_hasted);
    Some(match haste_limits() {
        Some((threshold, min, max)) if is_hasted && base > threshold => {
            (base / (1.0 + haste_pct / 100.0)).clamp(min, max)
        }
        _ => base,
    })
}

/// The spells that share the cooldown of the category.
pub fn category_spells(category: u32) -> impl Iterator<Item = u32> {
    rows()
        .filter(move |(_, row)| category != 0 && row.category == category)
        .map(|(spell, _)| spell)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn haste_shortens_the_global_cooldown_to_a_minimum() {
        let (hasted, fastest) = match ACTIVE {
            ClientProfile::Retail | ClientProfile::Ptr => (1250.0, 750.0),
            ClientProfile::Mists | ClientProfile::WowForever => (1250.0, 1000.0),
            _ => (1500.0, 1500.0),
        };
        let flash_of_light = |haste| hasted_global_cooldown_ms(19750, haste);
        assert_eq!(flash_of_light(0.0), Some(1500.0));
        assert_eq!(flash_of_light(20.0), Some(hasted));
        assert_eq!(flash_of_light(200.0), Some(fastest));
    }

    /// Crusader Strike.
    #[cfg(any(feature = "client-retail", feature = "client-ptr"))]
    #[test]
    fn haste_does_not_change_the_global_cooldown_of_an_ability() {
        assert_eq!(hasted_global_cooldown_ms(35395, 100.0), Some(1500.0));
    }

    #[cfg(any(
        feature = "client-era",
        feature = "client-anniversary",
        feature = "client-wrath",
        feature = "client-mists"
    ))]
    #[test]
    fn earth_shock_and_flame_shock_share_a_cooldown() {
        let (category, millis) = category_cooldown_ms(8042);
        assert_eq!(millis, 6000);
        assert!(
            category_spells(category).any(|spell| spell == 8050),
            "Flame Shock"
        );
    }
}
