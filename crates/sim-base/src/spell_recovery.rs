//! Cooldowns of spells, in milliseconds, from the tables of each client
//! (`tools/gen_spell_recovery.py`). Anniversary uses the tables of Era.
//! See `docs/specs/spell-recovery.md`.

#[cfg(test)]
use crate::client_profile::ACTIVE;
#[cfg(test)]
use crate::client_profile::ClientProfile;

pub mod table;

use table::{row, rows};

/// The global cooldown that a cast starts, or nothing if the spell does not wait for it. A spell
/// can wait for the global cooldown and start none (0).
///
/// The start recovery category decides: VERIFIED for the queries on Wrath, Retail, Mists and
/// Forever (clean room answer 147, item 1). INFERRED on the other clients.
pub fn global_cooldown_ms(spell_id: u32) -> Option<u32> {
    row(spell_id)?.global_ms
}

/// The charges of a spell. The spells of one category share them.
pub struct ChargeRecovery {
    pub category: u32,
    pub max_charges: u32,
    /// The recovery of one charge.
    pub seconds: f64,
}

pub fn charge_recovery(spell_id: u32) -> Option<ChargeRecovery> {
    let row = row(spell_id)?;
    (row.max_charges > 0).then(|| ChargeRecovery {
        category: row.charge_category,
        max_charges: row.max_charges,
        seconds: f64::from(row.charge_ms) / 1000.0,
    })
}

/// The spells that share the charges of the spell, with the spell itself.
pub fn charge_category_spells(spell_id: u32) -> impl Iterator<Item = u32> {
    let category = charge_recovery(spell_id).map(|charges| charges.category);
    category.into_iter().flat_map(|category| {
        rows()
            .filter(move |(_, row)| row.charge_category == category)
            .map(|(spell, _)| spell)
    })
}

/// The values of `GetSpellBaseCooldown`: the greater of the own time and the category time, also
/// without a category (VERIFIED, clean room answer 147, item 3), then the global cooldown.
pub fn base_cooldown_ms(spell_id: u32) -> (u32, u32) {
    row(spell_id).map_or((0, 0), |row| {
        (row.own_ms.max(row.category_ms), row.global_ms.unwrap_or(0))
    })
}

/// The cooldown of the spell alone; 0 without one.
pub fn own_cooldown_ms(spell_id: u32) -> u32 {
    row(spell_id).map_or(0, |row| row.own_ms)
}

/// The category of the spell and the cooldown that a cast starts for it; 0 without one.
///
/// A time without a category has no effect (INFERRED in clean room answer 147, item 3).
pub fn category_cooldown_ms(spell_id: u32) -> (u32, u32) {
    row(spell_id).map_or((0, 0), |row| (row.category, row.category_ms))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_global_cooldown_follows_the_category() {
        assert_eq!(global_cooldown_ms(642), Some(1500), "Divine Shield");
        let shield_of_the_righteous = match ACTIVE {
            ClientProfile::Retail | ClientProfile::Ptr | ClientProfile::Mists => None,
            // The ID is Shield of Righteousness.
            ClientProfile::Wrath => Some(1500),
            _ => return,
        };
        assert_eq!(global_cooldown_ms(53600), shield_of_the_righteous);
    }

    #[cfg(any(feature = "client-retail", feature = "client-ptr"))]
    #[test]
    fn charges_come_from_the_client_table() {
        let read = |spell| charge_recovery(spell).map(|row| (row.max_charges, row.seconds));
        assert_eq!(read(275779), Some((1, 11.0)), "Judgment");
        assert_eq!(read(35395), Some((2, 6.0)), "Crusader Strike");
        assert_eq!(read(642), None, "Divine Shield");
    }

    #[test]
    fn divine_shield_has_a_cooldown_of_five_minutes() {
        assert_eq!(base_cooldown_ms(642), (300_000, 1500));
        let (_, shared) = category_cooldown_ms(642);
        assert_eq!(own_cooldown_ms(642).max(shared), 300_000);
    }
}
