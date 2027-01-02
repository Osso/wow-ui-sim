//! The full item table of the active client, written by `tools/gen_item_catalog.py`.
//! That file has the layout. Lookups search the bytes; nothing is loaded at start.

use crate::sorted_entries::{Entries, u16_at, u32_at};

const HEADER_BYTES: usize = 8;
const RECORD_BYTES: usize = 33;
const ITEM_ONLY_BYTES: usize = 11;

#[cfg(all(feature = "profile-retail", not(feature = "client-ptr")))]
static CLIENT_BYTES: &[u8] = include_bytes!("../data/blizzard/items_retail.bin");
#[cfg(feature = "client-ptr")]
static CLIENT_BYTES: &[u8] = include_bytes!("../data/blizzard/items_ptr.bin");
#[cfg(feature = "client-wowforever")]
static CLIENT_BYTES: &[u8] = include_bytes!("../data/blizzard/items_wowforever.bin");
#[cfg(feature = "client-mists")]
static CLIENT_BYTES: &[u8] = include_bytes!("../data/blizzard/items_mists.bin");
#[cfg(feature = "client-wrath")]
static CLIENT_BYTES: &[u8] = include_bytes!("../data/blizzard/items_wrath.bin");
// The Anniversary client is the same 1.15.9 product and build as Era.
#[cfg(any(feature = "client-era", feature = "client-anniversary"))]
static CLIENT_BYTES: &[u8] = include_bytes!("../data/blizzard/items_era.bin");

/// One `ItemSparse` row with the icon and the class of its `Item` row. Icon 0: the client has none.
#[derive(Debug, PartialEq, Eq)]
pub struct ItemRow {
    pub name: &'static str,
    pub icon: u32,
    pub sell_price: u32,
    pub stackable: u32,
    pub item_level: u16,
    pub required_level: u16,
    pub item_set: u16,
    pub quality: u8,
    pub bonding: u8,
    pub inventory_type: u8,
    pub expansion_id: u8,
    pub class: u8,
    pub subclass: u8,
}

/// An `Item` row without an `ItemSparse` row. Icon 0: the client has none.
#[derive(Debug, PartialEq, Eq)]
pub struct ItemOnlyRow {
    pub icon: u32,
    pub inventory_type: u8,
    pub class: u8,
    pub subclass: u8,
}

#[derive(Clone, Copy)]
pub struct ItemTable {
    bytes: &'static [u8],
}

/// The table of the active client.
pub fn client_table() -> ItemTable {
    ItemTable {
        bytes: CLIENT_BYTES,
    }
}

impl ItemTable {
    pub fn row(self, id: u32) -> Option<ItemRow> {
        self.records().first(id).map(|record| self.read_row(record))
    }

    /// The icon of each record in the order of the item IDs, with repeats and 0.
    pub fn icons(self) -> impl Iterator<Item = u32> {
        let records = self.records();
        (records.start..records.end())
            .step_by(RECORD_BYTES)
            .map(move |start| u32_at(self.bytes, start + 8))
    }

    /// The client has an `Item` row but no `ItemSparse` row for the ID.
    pub fn item_only_row(self, id: u32) -> Option<ItemOnlyRow> {
        self.item_only().first(id).map(|entry| ItemOnlyRow {
            icon: u32_at(entry, 4),
            inventory_type: entry[8],
            class: entry[9],
            subclass: entry[10],
        })
    }

    fn read_row(self, record: &[u8]) -> ItemRow {
        ItemRow {
            name: self.name(u32_at(record, 4) as usize, usize::from(record[32])),
            icon: u32_at(record, 8),
            sell_price: u32_at(record, 12),
            stackable: u32_at(record, 16),
            item_level: u16_at(record, 20),
            required_level: u16_at(record, 22),
            item_set: u16_at(record, 24),
            quality: record[26],
            bonding: record[27],
            inventory_type: record[28],
            expansion_id: record[29],
            class: record[30],
            subclass: record[31],
        }
    }

    fn name(self, offset: usize, length: usize) -> &'static str {
        let start = self.item_only().end() + offset;
        std::str::from_utf8(&self.bytes[start..start + length]).expect("item names are UTF-8")
    }

    fn records(self) -> Entries {
        Entries {
            bytes: self.bytes,
            start: HEADER_BYTES,
            stride: RECORD_BYTES,
            count: u32_at(self.bytes, 0) as usize,
        }
    }

    fn item_only(self) -> Entries {
        Entries {
            bytes: self.bytes,
            start: self.records().end(),
            stride: ITEM_ONLY_BYTES,
            count: u32_at(self.bytes, 4) as usize,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `tools/test_gen_item_catalog.py` has the rows of this file.
    const FIXTURE: ItemTable = ItemTable {
        bytes: include_bytes!("../testdata/items_fixture.bin"),
    };

    #[test]
    fn a_row_has_all_values_of_the_generator() {
        let expected = ItemRow {
            name: "Épée",
            icon: 502,
            sell_price: 300_000_000,
            stackable: 2_147_483_647,
            item_level: 2500,
            required_level: 110,
            item_set: 2070,
            quality: 4,
            bonding: 2,
            inventory_type: 13,
            expansion_id: 254,
            class: 2,
            subclass: 7,
        };
        assert_eq!(FIXTURE.row(70000), Some(expected));
    }

    #[test]
    fn rows_can_share_a_name_and_can_have_no_icon() {
        let bread = FIXTURE.row(7).unwrap();
        assert_eq!((bread.name, bread.icon, bread.stackable), ("Bread", 11, 20));
        assert_eq!((bread.class, bread.subclass), (0, 5));
        assert_eq!((bread.required_level, bread.expansion_id), (0, 0));
        let shirt = FIXTURE.row(300).unwrap();
        assert_eq!((shirt.name, shirt.icon, shirt.class), ("Bread", 0, 4));
    }

    #[test]
    fn an_item_row_without_values_is_not_a_missing_item() {
        let expected = ItemOnlyRow {
            icon: 13,
            inventory_type: 5,
            class: 4,
            subclass: 3,
        };
        assert_eq!(FIXTURE.item_only_row(90000), Some(expected));
        assert_eq!(FIXTURE.item_only_row(20).map(|row| row.class), Some(9));
        assert!(FIXTURE.row(20).is_none() && FIXTURE.row(90000).is_none());
        for id in [0, 8, 299, 70001, u32::MAX] {
            assert!(FIXTURE.row(id).is_none() && FIXTURE.item_only_row(id).is_none());
        }
        assert!(FIXTURE.item_only_row(7).is_none());
    }
}
