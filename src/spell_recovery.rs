//! Cooldowns of spells, in milliseconds, from the tables of each client
//! (`tools/gen_spell_recovery.py`). Anniversary uses the tables of Era.
//! See `docs/specs/spell-recovery.md`.

use crate::client_profile::{ACTIVE, ClientProfile};

/// (spell ID, own cooldown, category, cooldown of the category, global cooldown, haste changes the
/// global cooldown, charges), sorted by spell ID. The global cooldown is -1 for a spell without the
/// start recovery category of it.
type RecoveryRow = (u32, u32, u32, u32, i32, bool, ChargeRow);

/// (charge category, maximum charges, recovery of one charge), all 0 without charges.
type ChargeRow = (u32, u32, u32);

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

/// The tables of Era, Anniversary, Wrath and Mists have each spell of the client that has a
/// cooldown. The others have only the spells with a simulator record and the use spells of items.
const TABLES_ARE_COMPLETE: bool = !cfg!(modern_retail_api);

/// The global cooldown of a spell that no table of the simulator has.
const DEFAULT_GLOBAL_COOLDOWN_MS: u32 = 1500;

fn row(spell_id: u32) -> Option<&'static RecoveryRow> {
    ROWS.binary_search_by_key(&spell_id, |row| row.0)
        .ok()
        .map(|index| &ROWS[index])
}

/// Whether a spell without a row has no cooldown. Otherwise its cooldown is not known.
fn tables_cover(spell_id: u32) -> bool {
    TABLES_ARE_COMPLETE || crate::spells::get_spell(spell_id).is_some()
}

/// The global cooldown that a cast starts, or nothing if the spell does not wait for it. A spell
/// can wait for the global cooldown and start none (0).
///
/// The start recovery category decides: VERIFIED for the queries on Wrath, Retail, Mists and
/// Forever (clean room answer 147, item 1). INFERRED on the other clients.
pub fn global_cooldown_ms(spell_id: u32) -> Option<u32> {
    match row(spell_id) {
        Some(row) => u32::try_from(row.4).ok(),
        None if tables_cover(spell_id) => None,
        None => Some(DEFAULT_GLOBAL_COOLDOWN_MS),
    }
}

/// The category of the spell and its start recovery category; 0 without one.
///
/// The tables hold only the start recovery category of the global cooldown.
pub fn cooldown_categories(spell_id: u32) -> (u32, u32) {
    const GLOBAL_RECOVERY_CATEGORY: u32 = 133;
    let category = row(spell_id).map_or(0, |row| row.2);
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
    let is_hasted = row(spell_id).is_some_and(|row| row.5);
    Some(match haste_limits() {
        Some((threshold, min, max)) if is_hasted && base > threshold => {
            (base / (1.0 + haste_pct / 100.0)).clamp(min, max)
        }
        _ => base,
    })
}

/// The charges of a spell. The spells of one category share them.
pub struct ChargeRecovery {
    pub category: u32,
    pub max_charges: u32,
    /// The recovery of one charge.
    pub seconds: f64,
}

pub fn charge_recovery(spell_id: u32) -> Option<ChargeRecovery> {
    let (category, max_charges, millis) = row(spell_id)?.6;
    (max_charges > 0 && millis > 0).then(|| ChargeRecovery {
        category,
        max_charges,
        seconds: f64::from(millis) / 1000.0,
    })
}

/// The spells that share the charges of the spell, with the spell itself.
pub fn charge_category_spells(spell_id: u32) -> impl Iterator<Item = u32> {
    let category = charge_recovery(spell_id).map(|charges| charges.category);
    ROWS.iter()
        .filter(move |row| category == Some(row.6.0))
        .map(|row| row.0)
}

/// Whether the client has the spell and the tables decide its cooldown.
pub fn has_cooldown_data(spell_id: u32) -> bool {
    if TABLES_ARE_COMPLETE {
        crate::spell_lookup::spell_exists(spell_id)
    } else {
        row(spell_id).is_some() || crate::spell_lookup::get_spell(spell_id).is_some()
    }
}

/// The values of `GetSpellBaseCooldown`: the greater of the own time and the category time, also
/// without a category (VERIFIED, clean room answer 147, item 3), then the global cooldown.
pub fn base_cooldown_ms(spell_id: u32) -> (u32, u32) {
    row(spell_id).map_or((0, 0), |row| {
        (row.1.max(row.3), u32::try_from(row.4).unwrap_or(0))
    })
}

/// The cooldown of the spell alone; 0 without one.
pub fn own_cooldown_ms(spell_id: u32) -> u32 {
    row(spell_id).map_or(0, |row| row.1)
}

/// The category of the spell and the cooldown that a cast starts for it; 0 without one.
///
/// A time without a category has no effect (INFERRED in clean room answer 147, item 3).
pub fn category_cooldown_ms(spell_id: u32) -> (u32, u32) {
    row(spell_id).map_or((0, 0), |row| (row.2, row.3))
}

/// The spells that share the cooldown of the category.
pub fn category_spells(category: u32) -> impl Iterator<Item = u32> {
    ROWS.iter()
        .filter(move |row| category != 0 && row.2 == category)
        .map(|row| row.0)
}

/// Whether the use spell of an item waits for the global cooldown. The table has a row for each
/// such spell, so a use spell without one does not wait.
pub fn use_spell_waits_for_global(spell_id: u32) -> bool {
    row(spell_id).is_some_and(|row| row.4 >= 0)
}

#[cfg(test)]
mod tests {
    use super::*;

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
