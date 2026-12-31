//! The tooltip details of the items of the active client, written by `tools/gen_item_details.py`.
//! That file has the layout. Lookups search the bytes; nothing is loaded at start.

use crate::sorted_entries::{Entries, u16_at, u32_at};

const HEADER_BYTES: usize = 4;
const RECORD_BYTES: usize = 18;

#[cfg(all(feature = "profile-retail", not(feature = "client-ptr")))]
static CLIENT_BYTES: &[u8] = include_bytes!("../data/item_details_retail.bin");
#[cfg(feature = "client-ptr")]
static CLIENT_BYTES: &[u8] = include_bytes!("../data/item_details_ptr.bin");
#[cfg(feature = "client-wowforever")]
static CLIENT_BYTES: &[u8] = include_bytes!("../data/item_details_wowforever.bin");
#[cfg(feature = "client-mists")]
static CLIENT_BYTES: &[u8] = include_bytes!("../data/item_details_mists.bin");
#[cfg(feature = "client-wrath")]
static CLIENT_BYTES: &[u8] = include_bytes!("../data/item_details_wrath.bin");
// The Anniversary client is the same 1.15.9 product and build as Era.
#[cfg(any(feature = "client-era", feature = "client-anniversary"))]
static CLIENT_BYTES: &[u8] = include_bytes!("../data/item_details_era.bin");

#[derive(Debug, Default, PartialEq, Eq)]
pub struct ItemDetails {
    pub description: &'static str,
    /// The largest number that a player can have. 0: no limit.
    pub max_count: u32,
    /// Bit 0 is class 1. 0: no limit. A mask can name all classes, and classes that do not exist.
    pub class_mask: u16,
    /// 0 on Retail, PTR and Forever, whose tables do not have it.
    pub durability: u16,
}

/// The details of an item of the active client. An item without any has the default values.
pub fn item_details(id: u32) -> ItemDetails {
    details_in(CLIENT_BYTES, id)
}

fn details_in(bytes: &'static [u8], id: u32) -> ItemDetails {
    let records = Entries {
        bytes,
        start: HEADER_BYTES,
        stride: RECORD_BYTES,
        count: u32_at(bytes, 0) as usize,
    };
    let Some(record) = records.first(id) else {
        return ItemDetails::default();
    };
    let start = records.end() + u32_at(record, 4) as usize;
    let end = start + usize::from(u16_at(record, 16));
    ItemDetails {
        description: std::str::from_utf8(&bytes[start..end]).expect("descriptions are UTF-8"),
        max_count: u32_at(record, 8),
        class_mask: u16_at(record, 12),
        durability: u16_at(record, 14),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `tools/test_gen_item_details.py` has the rows of this file.
    static FIXTURE: &[u8] = include_bytes!("../testdata/item_details_fixture.bin");

    #[test]
    fn a_record_has_all_values_of_the_generator() {
        let expected = ItemDetails {
            description: "Épée d'or",
            max_count: 2_147_483_647,
            class_mask: 32767,
            durability: 300,
        };
        assert_eq!(details_in(FIXTURE, 70000), expected);
        let bread = details_in(FIXTURE, 7);
        assert_eq!((bread.description, bread.max_count), ("Old bread", 0));
        let limited = details_in(FIXTURE, 300);
        assert_eq!(limited.description, "Old bread");
        assert_eq!((limited.max_count, limited.class_mask), (1, 0xFFD0));
    }

    #[test]
    fn an_item_without_a_record_has_no_details() {
        for id in [0, 8, 70001, u32::MAX] {
            assert_eq!(details_in(FIXTURE, id), ItemDetails::default(), "{id}");
        }
    }
}
