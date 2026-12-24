//! Cooldowns of spells, in milliseconds, from the tables of each client
//! (`tools/gen_spell_recovery.py`). Anniversary uses the tables of Era.
//! See `docs/specs/spell-recovery.md`.

/// (spell ID, own cooldown, category, cooldown of the category, global cooldown), sorted by spell
/// ID. The global cooldown is -1 for a spell without the start recovery category of it.
type RecoveryRow = (u32, u32, u32, u32, i32);

#[cfg(feature = "client-retail")]
static ROWS: &[RecoveryRow] = include!("../data/spell_recovery/retail.rs");
#[cfg(feature = "client-ptr")]
static ROWS: &[RecoveryRow] = include!("../data/spell_recovery/ptr.rs");
#[cfg(feature = "client-wowforever")]
static ROWS: &[RecoveryRow] = include!("../data/spell_recovery/wowforever.rs");
#[cfg(feature = "client-wrath")]
static ROWS: &[RecoveryRow] = include!("../data/spell_recovery/wrath.rs");
#[cfg(feature = "client-mists")]
static ROWS: &[RecoveryRow] = include!("../data/spell_recovery/mists.rs");
#[cfg(any(feature = "client-era", feature = "client-anniversary"))]
static ROWS: &[RecoveryRow] = include!("../data/spell_recovery/era.rs");

/// The global cooldown of a spell that no table of the simulator has.
const DEFAULT_GLOBAL_COOLDOWN_MS: u32 = 1500;

fn row(spell_id: u32) -> Option<&'static RecoveryRow> {
    ROWS.binary_search_by_key(&spell_id, |row| row.0)
        .ok()
        .map(|index| &ROWS[index])
}

/// The global cooldown that a cast starts, or nothing if the spell does not wait for it. A spell
/// can wait for the global cooldown and start none (0).
///
/// VERIFIED on Wrath: the start recovery category decides. INFERRED on the other clients, and
/// INFERRED that haste does not change the time (clean room request 147, items 1 and 2).
pub fn global_cooldown_ms(spell_id: u32) -> Option<u32> {
    match row(spell_id) {
        Some(row) => u32::try_from(row.4).ok(),
        None if crate::spells::get_spell(spell_id).is_none() => Some(DEFAULT_GLOBAL_COOLDOWN_MS),
        None => None,
    }
}

/// The cooldown of the spell alone; 0 without one.
pub fn own_cooldown_ms(spell_id: u32) -> u32 {
    row(spell_id).map_or(0, |row| row.1)
}

/// The cooldown that a cast starts for its category, and the spells of the category.
///
/// INFERRED: a time without a category has no effect (clean room request 147, item 3).
pub fn category_cooldown(spell_id: u32) -> Option<(u32, impl Iterator<Item = u32>)> {
    let &(_, _, category, millis, _) = row(spell_id)?;
    let members = ROWS.iter().filter(move |row| row.2 == category);
    (category != 0 && millis != 0).then(|| (millis, members.map(|row| row.0)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::client_profile::{ACTIVE, ClientProfile};

    #[test]
    fn the_global_cooldown_follows_the_category() {
        assert!(ROWS.is_sorted_by(|a, b| a.0 < b.0));
        assert_eq!(global_cooldown_ms(642), Some(1500), "Divine Shield");
        let shield_of_the_righteous = match ACTIVE {
            ClientProfile::Retail | ClientProfile::Ptr | ClientProfile::Mists => None,
            // The ID is Shield of Righteousness.
            ClientProfile::Wrath => Some(1500),
            _ => return,
        };
        assert_eq!(global_cooldown_ms(53600), shield_of_the_righteous);
    }

    #[test]
    fn divine_shield_has_a_cooldown_of_five_minutes() {
        let shared = category_cooldown(642).map_or(0, |(millis, _)| millis);
        assert_eq!(own_cooldown_ms(642).max(shared), 300_000);
    }

    #[cfg(any(
        feature = "client-era",
        feature = "client-anniversary",
        feature = "client-wrath",
        feature = "client-mists"
    ))]
    #[test]
    fn earth_shock_and_flame_shock_share_a_cooldown() {
        let (millis, mut members) = category_cooldown(8042).expect("Earth Shock has a category");
        assert_eq!(millis, 6000);
        assert!(members.any(|spell| spell == 8050), "Flame Shock");
    }
}
