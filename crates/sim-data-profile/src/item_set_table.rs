//! The item sets of the active client, written by `tools/gen_item_sets.py`.
//! That file has the layout. Lookups search the bytes; nothing is loaded at start.

use crate::sorted_entries::{Entries, u16_at, u32_at};

const HEADER_BYTES: usize = 4;
const RECORD_BYTES: usize = 12;
const BONUS_BYTES: usize = 8;
const PIECE_BYTES: usize = 4;
/// `ItemSet.SetFlags`: the bonuses of the set have no effect any more.
const LEGACY_FLAG: u8 = 1;

#[cfg(all(feature = "profile-retail", not(feature = "client-ptr")))]
static CLIENT_BYTES: &[u8] = include_bytes!("../data/blizzard/item_sets_retail.bin");
#[cfg(feature = "client-ptr")]
static CLIENT_BYTES: &[u8] = include_bytes!("../data/blizzard/item_sets_ptr.bin");
#[cfg(feature = "client-wowforever")]
static CLIENT_BYTES: &[u8] = include_bytes!("../data/blizzard/item_sets_wowforever.bin");
#[cfg(feature = "client-mists")]
static CLIENT_BYTES: &[u8] = include_bytes!("../data/blizzard/item_sets_mists.bin");
#[cfg(feature = "client-wrath")]
static CLIENT_BYTES: &[u8] = include_bytes!("../data/blizzard/item_sets_wrath.bin");
// The Anniversary client is the same 1.15.9 product and build as Era.
#[cfg(any(feature = "client-era", feature = "client-anniversary"))]
static CLIENT_BYTES: &[u8] = include_bytes!("../data/blizzard/item_sets_era.bin");

#[derive(Debug, PartialEq, Eq)]
pub struct ItemSet {
    pub name: &'static str,
    pub is_legacy: bool,
    /// The items in the order of the client.
    pub pieces: Vec<u32>,
    /// Sorted by the number of pieces.
    pub bonuses: Vec<SetBonus>,
}

#[derive(Debug, PartialEq, Eq)]
pub struct SetBonus {
    pub spell: u32,
    /// The specialization that has the bonus. 0: all.
    pub specialization: u16,
    /// The number of worn pieces that gives the bonus.
    pub pieces: u16,
}

/// The set of the active client with the ID.
pub fn item_set(id: u32) -> Option<ItemSet> {
    set_in(CLIENT_BYTES, id)
}

fn set_in(bytes: &'static [u8], id: u32) -> Option<ItemSet> {
    let records = Entries {
        bytes,
        start: HEADER_BYTES,
        stride: RECORD_BYTES,
        count: u32_at(bytes, 0) as usize,
    };
    let record = records.first(id)?;
    let data = &bytes[records.end() + u32_at(record, 4) as usize..];
    let (bonuses, data) = data.split_at(usize::from(record[8]) * BONUS_BYTES);
    let (pieces, data) = data.split_at(usize::from(record[9]) * PIECE_BYTES);
    let name = &data[..usize::from(record[10])];
    Some(ItemSet {
        name: std::str::from_utf8(name).expect("names are UTF-8"),
        is_legacy: record[11] & LEGACY_FLAG != 0,
        pieces: pieces
            .chunks(PIECE_BYTES)
            .map(|piece| u32_at(piece, 0))
            .collect(),
        bonuses: bonuses.chunks(BONUS_BYTES).map(bonus).collect(),
    })
}

fn bonus(bytes: &[u8]) -> SetBonus {
    SetBonus {
        spell: u32_at(bytes, 0),
        specialization: u16_at(bytes, 4),
        pieces: u16_at(bytes, 6),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `tools/test_gen_item_sets.py` has the rows of this file.
    static FIXTURE: &[u8] = include_bytes!("../testdata/item_sets_fixture.bin");

    #[test]
    fn a_set_has_its_pieces_in_order_and_its_bonuses_by_number() {
        let bonus = |spell, specialization, pieces| SetBonus {
            spell,
            specialization,
            pieces,
        };
        let expected = ItemSet {
            name: "Épée d'or",
            is_legacy: true,
            pieces: vec![70001, 7],
            bonuses: vec![bonus(70000, 0, 2), bonus(900, 71, 4)],
        };
        assert_eq!(set_in(FIXTURE, 300), Some(expected));
    }

    #[test]
    fn a_set_can_have_no_bonus_and_an_unknown_set_is_none() {
        let rings = set_in(FIXTURE, 5).unwrap();
        assert_eq!((rings.name, rings.is_legacy), ("Two Rings", false));
        assert_eq!((rings.pieces, rings.bonuses), (vec![20, 10], vec![]));
        assert_eq!(set_in(FIXTURE, 6), None);
    }
}
