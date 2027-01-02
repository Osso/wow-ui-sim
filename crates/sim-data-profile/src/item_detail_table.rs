//! The tooltip details of the items of the active client, written by `tools/gen_item_details.py`.
//! That file has the layout. Lookups search the bytes; nothing is loaded at start.

use crate::sorted_entries::{Entries, u16_at, u32_at};

const HEADER_BYTES: usize = 4;
const RECORD_BYTES: usize = 20;
const CONJURED: u16 = 1;
const STARTS_QUEST: u16 = 1 << 1;
const BINDS_TO_ACCOUNT: u16 = 1 << 2;
const BINDS_TO_BNET_ACCOUNT: u16 = 1 << 3;
const OPENS: u16 = 1 << 4;
const IS_READABLE: u16 = 1 << 5;
const IS_PROSPECTABLE: u16 = 1 << 6;
const IS_MILLABLE: u16 = 1 << 7;
const HAS_RANDOM_STATS: u16 = 1 << 8;
const HAS_INACTIVE_EFFECTS: u16 = 1 << 9;
const IS_NEVER_DISENCHANTED: u16 = 1 << 10;
const BELONGS_TO_PLACE: u16 = 1 << 11;
const IS_ALWAYS_DISENCHANTED: u16 = 1 << 12;

#[cfg(all(feature = "profile-retail", not(feature = "client-ptr")))]
static CLIENT_BYTES: &[u8] = include_bytes!("../data/blizzard/item_details_retail.bin");
#[cfg(feature = "client-ptr")]
static CLIENT_BYTES: &[u8] = include_bytes!("../data/blizzard/item_details_ptr.bin");
#[cfg(feature = "client-wowforever")]
static CLIENT_BYTES: &[u8] = include_bytes!("../data/blizzard/item_details_wowforever.bin");
#[cfg(feature = "client-mists")]
static CLIENT_BYTES: &[u8] = include_bytes!("../data/blizzard/item_details_mists.bin");
#[cfg(feature = "client-wrath")]
static CLIENT_BYTES: &[u8] = include_bytes!("../data/blizzard/item_details_wrath.bin");
// The Anniversary client is the same 1.15.9 product and build as Era.
#[cfg(any(feature = "client-era", feature = "client-anniversary"))]
static CLIENT_BYTES: &[u8] = include_bytes!("../data/blizzard/item_details_era.bin");

#[derive(Debug, Default, PartialEq, Eq)]
pub struct ItemDetails {
    pub description: &'static str,
    /// The largest number that a player can have. 0: no limit.
    pub max_count: u32,
    /// Bit 0 is class 1. 0: no limit. A mask can name all classes, and classes that do not exist.
    pub class_mask: u16,
    /// 0 on Retail, PTR and Forever, whose tables do not have it.
    pub durability: u16,
    flags: u16,
}

impl ItemDetails {
    pub fn is_conjured(&self) -> bool {
        self.flags & CONJURED != 0
    }

    pub fn starts_quest(&self) -> bool {
        self.flags & STARTS_QUEST != 0
    }

    pub fn binds_to_account(&self) -> bool {
        self.flags & BINDS_TO_ACCOUNT != 0
    }

    /// A container without a lock that a right click opens.
    pub fn opens(&self) -> bool {
        self.flags & OPENS != 0
    }

    /// The item has a text page. Only the files of Retail, PTR and Forever have this value and those below.
    pub fn is_readable(&self) -> bool {
        self.flags & IS_READABLE != 0
    }

    pub fn is_prospectable(&self) -> bool {
        self.flags & IS_PROSPECTABLE != 0
    }

    pub fn is_millable(&self) -> bool {
        self.flags & IS_MILLABLE != 0
    }

    /// Each copy gets its stats when a player gets it.
    pub fn has_random_stats(&self) -> bool {
        self.flags & HAS_RANDOM_STATS != 0
    }

    /// The effects of the item do not work any more.
    pub fn has_inactive_effects(&self) -> bool {
        self.flags & HAS_INACTIVE_EFFECTS != 0
    }

    pub fn is_never_disenchanted(&self) -> bool {
        self.flags & IS_NEVER_DISENCHANTED != 0
    }

    /// The item belongs to one instance or zone.
    pub fn belongs_to_place(&self) -> bool {
        self.flags & BELONGS_TO_PLACE != 0
    }

    /// The item is disenchanted also when no disenchant loot fits.
    pub fn is_always_disenchanted(&self) -> bool {
        self.flags & IS_ALWAYS_DISENCHANTED != 0
    }

    /// The second flag has a meaning only with the first one.
    pub fn binds_to_bnet_account(&self) -> bool {
        self.binds_to_account() && self.flags & BINDS_TO_BNET_ACCOUNT != 0
    }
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
        flags: u16_at(record, 18),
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
            flags: 0,
        };
        assert_eq!(details_in(FIXTURE, 70000), expected);
        let bread = details_in(FIXTURE, 7);
        assert_eq!((bread.description, bread.max_count), ("Old bread", 0));
        let limited = details_in(FIXTURE, 300);
        assert_eq!(limited.description, "Old bread");
        assert_eq!((limited.max_count, limited.class_mask), (1, 0xFFD0));
    }

    #[test]
    fn the_flags_of_the_generator_have_these_names() {
        let quest = details_in(FIXTURE, 400);
        assert!(quest.is_conjured() && quest.starts_quest() && !quest.binds_to_account());
        let account = details_in(FIXTURE, 500);
        assert!(account.binds_to_account() && !account.binds_to_bnet_account());
        assert!(details_in(FIXTURE, 600).opens() && !details_in(FIXTURE, 700).opens());
        let book = details_in(FIXTURE, 800);
        assert!(book.is_readable() && !book.opens() && !details_in(FIXTURE, 600).is_readable());
        let ore = details_in(FIXTURE, 900);
        assert!(ore.is_prospectable() && !ore.is_millable() && ore.has_random_stats());
        assert!(ore.has_inactive_effects() && ore.is_never_disenchanted());
        assert!(!ore.belongs_to_place() && !ore.is_always_disenchanted());
        let herb = details_in(FIXTURE, 1000);
        assert!(herb.is_millable() && !herb.is_prospectable() && !herb.has_random_stats());
        assert!(herb.belongs_to_place() && herb.is_always_disenchanted());
        assert!(!herb.has_inactive_effects() && !herb.is_never_disenchanted());
        let normal = details_in(FIXTURE, 300);
        assert!(!normal.binds_to_account() && !normal.binds_to_bnet_account());
        assert!(!normal.is_conjured() && !normal.starts_quest());
    }

    #[test]
    fn an_item_without_a_record_has_no_details() {
        for id in [0, 8, 70001, u32::MAX] {
            assert_eq!(details_in(FIXTURE, id), ItemDetails::default(), "{id}");
        }
    }
}
