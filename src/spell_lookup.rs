//! Lookups in the spell table of the client. See `docs/specs/client-spell-table.md`.

pub use crate::spells::get_spell;
use sim_data_profile::spell_table::{self, SpellFlag};

/// The name of a spell of the client, which can be empty. `None`: the client does not have the
/// spell.
pub fn get_spell_name(id: u32) -> Option<&'static str> {
    get_spell(id).map(|spell| spell.name)
}

/// The icon of a spell of the client. `None`: the client does not have the spell, or the spell
/// has no icon.
pub fn get_spell_icon(id: u32) -> Option<u32> {
    let icon = get_spell(id)?.icon_file_data_id;
    (icon != 0).then_some(icon)
}

/// Whether the client has the spell.
pub fn spell_exists(id: u32) -> bool {
    get_spell(id).is_some()
}

/// Whether the table of the client has the attribute for the spell.
pub fn has_flag(id: u32, flag: SpellFlag) -> bool {
    let row = spell_table::client_table().row(id);
    row.is_some_and(|row| row.has(flag))
}

/// The size of the effect list of a spell of the client.
pub(crate) fn effect_count(id: u32) -> Option<u32> {
    let row = spell_table::client_table().row(id)?;
    Some(row.effect_count.into())
}

/// Read a set of spell IDs with one bit for each ID; bit 0 of byte 0 is ID 0.
pub(crate) fn has_bit(set: &[u8], id: u32) -> bool {
    set.get(id as usize / 8)
        .is_some_and(|&bits| bits & (1u8 << (id % 8)) != 0)
}

#[cfg(test)]
mod tests {
    use super::{SpellFlag, get_spell, has_flag};

    #[test]
    fn brown_horse_has_catalog_spell_metadata() {
        let spell = get_spell(458).expect("Brown Horse must have generated spell backing");
        assert_eq!(spell.name, "Brown Horse");
        assert_eq!(spell.icon_file_data_id, 132261);
    }

    fn is_trade_spell(spell: u32) -> bool {
        has_flag(spell, SpellFlag::TradeSpell)
    }

    #[test]
    fn recipes_are_trade_spells_and_gathering_is_not() {
        assert!(is_trade_spell(2657), "Smelt Copper");
        assert!(is_trade_spell(3323), "Runed Copper Gauntlets");
        for (spell, name) in [
            (13262, "Disenchant"),
            (2575, "Mining"),
            (2366, "Herb Gathering"),
            (8613, "Skinning"),
            (7620, "Fishing"),
            (133, "Fireball"),
            (0, "no spell"),
        ] {
            assert!(!is_trade_spell(spell), "{name}");
        }
    }

    /// This recipe has no attribute in the table of Era.
    #[test]
    fn an_enchanting_recipe_follows_the_table_of_the_client() {
        let expected = !cfg!(any(feature = "client-era", feature = "client-anniversary"));
        assert_eq!(
            is_trade_spell(7418),
            expected,
            "Enchant Bracer - Minor Health"
        );
    }
}
