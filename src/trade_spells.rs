//! Spells with the trade spell attribute (`SpellMisc.Attributes[0]` bit 0x20), from the tables of
//! each client (`tools/gen_cast_times.py`). See `docs/specs/spell-cast-times.md`.

/// Sorted by spell ID.
#[cfg(feature = "client-retail")]
static TRADE_SPELLS: &[u32] = include!("../data/trade_spells/retail.rs");
#[cfg(feature = "client-ptr")]
static TRADE_SPELLS: &[u32] = include!("../data/trade_spells/ptr.rs");
#[cfg(feature = "client-wowforever")]
static TRADE_SPELLS: &[u32] = include!("../data/trade_spells/wowforever.rs");
#[cfg(feature = "client-wrath")]
static TRADE_SPELLS: &[u32] = include!("../data/trade_spells/wrath.rs");
#[cfg(feature = "client-mists")]
static TRADE_SPELLS: &[u32] = include!("../data/trade_spells/mists.rs");
#[cfg(any(feature = "client-era", feature = "client-anniversary"))]
static TRADE_SPELLS: &[u32] = include!("../data/trade_spells/era.rs");

/// `isTradeSkill` of the cast queries; false for a spell without a table row.
pub fn is_trade_spell(spell_id: u32) -> bool {
    TRADE_SPELLS.binary_search(&spell_id).is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recipes_are_trade_spells_and_gathering_is_not() {
        assert!(TRADE_SPELLS.is_sorted());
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
