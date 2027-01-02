//! Reads the recovery table of the active client. `tools/gen_spell_recovery.py` writes it and has
//! the layout. Lookups search the bytes; nothing is loaded at start.

const HEADER_BYTES: usize = 8;
const WORD_BYTES: usize = 4;
const VALUES_BYTES: usize = 8 * WORD_BYTES;
const INDEX_BYTES: usize = 2;

#[cfg(feature = "client-retail")]
static CLIENT_BYTES: &[u8] = include_bytes!("../../../../data/blizzard/spell_recovery/retail.bin");
#[cfg(feature = "client-ptr")]
static CLIENT_BYTES: &[u8] = include_bytes!("../../../../data/blizzard/spell_recovery/ptr.bin");
#[cfg(feature = "client-wowforever")]
static CLIENT_BYTES: &[u8] =
    include_bytes!("../../../../data/blizzard/spell_recovery/wowforever.bin");
#[cfg(feature = "client-wrath")]
static CLIENT_BYTES: &[u8] = include_bytes!("../../../../data/blizzard/spell_recovery/wrath.bin");
#[cfg(feature = "client-mists")]
static CLIENT_BYTES: &[u8] = include_bytes!("../../../../data/blizzard/spell_recovery/mists.bin");
#[cfg(any(feature = "client-era", feature = "client-anniversary"))]
static CLIENT_BYTES: &[u8] = include_bytes!("../../../../data/blizzard/spell_recovery/era.bin");

/// The recovery of a spell. The times are milliseconds.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RecoveryRow {
    pub own_ms: u32,
    /// 0 without one.
    pub category: u32,
    pub category_ms: u32,
    /// Nothing for a spell without the start recovery category of the global cooldown.
    pub global_ms: Option<u32>,
    /// Haste changes the global cooldown.
    pub is_hasted: bool,
    /// The charge category and the charges are all 0 without charges.
    pub charge_category: u32,
    pub max_charges: u32,
    /// The recovery of one charge.
    pub charge_ms: u32,
}

/// The recovery of the spell; nothing for a spell without one.
pub fn row(spell_id: u32) -> Option<RecoveryRow> {
    find(spell_id).map(row_at)
}

/// All spells with a recovery, by ascending ID.
pub fn rows() -> impl Iterator<Item = (u32, RecoveryRow)> {
    (0..spell_count()).map(|index| (spell_at(index), row_at(index)))
}

/// Position of the spell in the ascending IDs.
fn find(spell_id: u32) -> Option<usize> {
    let ids = &CLIENT_BYTES[HEADER_BYTES..HEADER_BYTES + spell_count() * WORD_BYTES];
    let (ids, _) = ids.as_chunks();
    ids.binary_search_by_key(&spell_id, |id| u32::from_le_bytes(*id))
        .ok()
}

fn spell_count() -> usize {
    word_at(0) as usize
}

fn spell_at(index: usize) -> u32 {
    word_at(HEADER_BYTES + index * WORD_BYTES)
}

fn row_at(index: usize) -> RecoveryRow {
    let sets = HEADER_BYTES + spell_count() * WORD_BYTES;
    let indexes = sets + word_at(WORD_BYTES) as usize * VALUES_BYTES;
    let index = indexes + index * INDEX_BYTES;
    let set = u16::from_le_bytes([CLIENT_BYTES[index], CLIENT_BYTES[index + 1]]);
    let value = |column| word_at(sets + usize::from(set) * VALUES_BYTES + column * WORD_BYTES);
    RecoveryRow {
        own_ms: value(0),
        category: value(1),
        category_ms: value(2),
        // The table has -1 for nothing.
        global_ms: u32::try_from(value(3) as i32).ok(),
        is_hasted: value(4) != 0,
        charge_category: value(5),
        max_charges: value(6),
        charge_ms: value(7),
    }
}

fn word_at(offset: usize) -> u32 {
    let bytes = &CLIENT_BYTES[offset..offset + WORD_BYTES];
    u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]])
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::client_profile::{ACTIVE, ClientProfile};

    /// The spell count that the generator wrote, so that a cut file fails here.
    fn generated_spells() -> u64 {
        let provenance = include_str!("../../../../data/blizzard/spell_recovery/provenance.json");
        let provenance: serde_json::Value = serde_json::from_str(provenance).unwrap();
        let client = match ACTIVE {
            ClientProfile::Anniversary => ClientProfile::Era,
            client => client,
        };
        provenance[client.cache_subdir()]["spells"]
            .as_u64()
            .unwrap()
    }

    #[test]
    fn the_search_finds_each_spell_of_the_generator() {
        assert_eq!(rows().count() as u64, generated_spells());
        assert!(rows().is_sorted_by(|left, right| left.0 < right.0));
        for (spell, values) in rows() {
            assert_eq!(row(spell), Some(values), "{spell}");
        }
        assert_eq!(row(0), None);
        assert_eq!(row(u32::MAX), None);
    }
}
