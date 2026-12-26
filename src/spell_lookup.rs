//! Lookups in the spell table of the client. See `docs/specs/client-spell-table.md`.

#[cfg(not(feature = "retail-12-1-5"))]
mod supplemental;

use crate::spells::SpellInfo;
use sim_data_profile::spell_table::{self, SpellFlag, SpellRow};

#[cfg(feature = "retail-12-1-5")]
pub use crate::spells::get_spell;

#[cfg(not(feature = "retail-12-1-5"))]
pub fn get_spell(id: u32) -> Option<SpellInfo> {
    crate::spells::get_spell(id).or_else(|| supplemental::spell_info(id))
}

/// The row of the spell in the table of the client.
fn client_row(id: u32) -> Option<SpellRow> {
    spell_table::client_table().row(id)
}

/// A spell of the Forever cache that the host supplies. It is before the table of the client.
fn supplied_spell(id: u32) -> Option<&'static SpellInfo> {
    if crate::client_profile::ACTIVE != crate::client_profile::ClientProfile::WowForever {
        return None;
    }
    crate::forever_spell_runtime::spell(id)
}

/// The name of a spell of the client, which can be empty. `None`: the client does not have the
/// spell.
pub fn get_spell_name(id: u32) -> Option<&'static str> {
    if let Some(spell) = supplied_spell(id) {
        return Some(spell.name);
    }
    client_row(id).map(|row| row.name)
}

/// The icon of a spell of the client. `None`: the client does not have the spell, or the spell
/// has no icon.
pub fn get_spell_icon(id: u32) -> Option<u32> {
    let icon = match supplied_spell(id) {
        Some(spell) => spell.icon_file_data_id,
        None => client_row(id)?.icon,
    };
    (icon != 0).then_some(icon)
}

/// Whether the client has the spell, also when the simulator has no record of it.
pub fn spell_exists(id: u32) -> bool {
    supplied_spell(id).is_some() || client_row(id).is_some()
}

/// Whether the table of the client has the attribute for the spell.
pub fn has_flag(id: u32, flag: SpellFlag) -> bool {
    client_row(id).is_some_and(|row| row.has(flag))
}

/// Read a set of spell IDs with one bit for each ID; bit 0 of byte 0 is ID 0.
pub(crate) fn has_bit(set: &[u8], id: u32) -> bool {
    set.get(id as usize / 8)
        .is_some_and(|&bits| bits & (1u8 << (id % 8)) != 0)
}

#[cfg(test)]
mod tests {
    use super::get_spell;

    #[test]
    fn brown_horse_has_catalog_spell_metadata() {
        let spell = get_spell(458).expect("Brown Horse must have generated spell backing");
        assert_eq!(spell.name, "Brown Horse");
        assert_eq!(spell.icon_file_data_id, 132261);
    }
}
