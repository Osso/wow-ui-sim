//! Spells that a player in combat cannot cast (`SpellMisc.Attributes[0]` bit 28), from the tables of
//! each client (`tools/gen_cast_times.py`). See `docs/specs/item-use.md`.

/// Sorted by spell ID.
#[cfg(feature = "client-retail")]
static PEACEFUL_SPELLS: &[u32] = include!("../../../data/blizzard/peaceful_spells/retail.rs");
#[cfg(feature = "client-ptr")]
static PEACEFUL_SPELLS: &[u32] = include!("../../../data/blizzard/peaceful_spells/ptr.rs");
#[cfg(feature = "client-wowforever")]
static PEACEFUL_SPELLS: &[u32] = include!("../../../data/blizzard/peaceful_spells/wowforever.rs");
#[cfg(feature = "client-wrath")]
static PEACEFUL_SPELLS: &[u32] = include!("../../../data/blizzard/peaceful_spells/wrath.rs");
#[cfg(feature = "client-mists")]
static PEACEFUL_SPELLS: &[u32] = include!("../../../data/blizzard/peaceful_spells/mists.rs");
#[cfg(any(feature = "client-era", feature = "client-anniversary"))]
static PEACEFUL_SPELLS: &[u32] = include!("../../../data/blizzard/peaceful_spells/era.rs");

/// VERIFIED on Retail and Mists (clean room answer 306, B); INFERRED on the other clients. The
/// auras that allow such a spell in combat are not modeled.
pub fn is_peaceful_spell(spell_id: u32) -> bool {
    PEACEFUL_SPELLS.binary_search(&spell_id).is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn food_is_peaceful_and_fireball_is_not() {
        assert!(PEACEFUL_SPELLS.is_sorted());
        assert!(is_peaceful_spell(433), "Food");
        assert!(!is_peaceful_spell(133), "Fireball");
    }
}
