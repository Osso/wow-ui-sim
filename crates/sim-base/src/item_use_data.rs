//! Charges and cooldowns of the use effects of items, from the tables of each client
//! (`tools/gen_item_use.py`). See `docs/specs/item-use.md`.

/// Records of 16 bytes, sorted by effect ID, little endian: effect ID (u32), cooldown (i32),
/// category cooldown (i32), spell category (u16), charges (i16).
#[cfg(feature = "client-retail")]
static ITEM_USES: &[u8] = include_bytes!("../../../data/blizzard/item_use/retail.bin");
#[cfg(feature = "client-ptr")]
static ITEM_USES: &[u8] = include_bytes!("../../../data/blizzard/item_use/ptr.bin");
#[cfg(feature = "client-wowforever")]
static ITEM_USES: &[u8] = include_bytes!("../../../data/blizzard/item_use/wowforever.bin");
#[cfg(feature = "client-wrath")]
static ITEM_USES: &[u8] = include_bytes!("../../../data/blizzard/item_use/wrath.bin");
#[cfg(feature = "client-mists")]
static ITEM_USES: &[u8] = include_bytes!("../../../data/blizzard/item_use/mists.bin");
#[cfg(any(feature = "client-era", feature = "client-anniversary"))]
static ITEM_USES: &[u8] = include_bytes!("../../../data/blizzard/item_use/era.bin");

/// The times are in milliseconds; -1 is an absent time.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ItemUse {
    pub cooldown_ms: i32,
    pub category_cooldown_ms: i32,
    /// 0 without a category.
    pub category: u32,
    /// A negative count destroys the item with its last charge; 0 is no count.
    pub charges: i32,
}

const NO_RECORD: ItemUse = ItemUse {
    cooldown_ms: -1,
    category_cooldown_ms: -1,
    category: 0,
    charges: 0,
};

fn records() -> &'static [[u8; 16]] {
    ITEM_USES.as_chunks().0
}

fn effect_id(record: &[u8; 16]) -> u32 {
    u32::from_le_bytes([record[0], record[1], record[2], record[3]])
}

fn decode(record: &[u8; 16]) -> ItemUse {
    let long = |at: usize| {
        i32::from_le_bytes([record[at], record[at + 1], record[at + 2], record[at + 3]])
    };
    ItemUse {
        cooldown_ms: long(4),
        category_cooldown_ms: long(8),
        category: u16::from_le_bytes([record[12], record[13]]).into(),
        charges: i16::from_le_bytes([record[14], record[15]]).into(),
    }
}

/// The use effect of the ID of `ITEM_EFFECTS`.
pub fn item_use(effect: u32) -> ItemUse {
    let records = records();
    records
        .binary_search_by_key(&effect, effect_id)
        .map_or(NO_RECORD, |index| decode(&records[index]))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::client_profile::{ACTIVE, ClientProfile};

    /// The record count that the generator wrote, so that a cut file fails here.
    fn generated_rows() -> u64 {
        let provenance = include_str!("../../../data/blizzard/item_use/provenance.json");
        let provenance: serde_json::Value = serde_json::from_str(provenance).unwrap();
        let client = match ACTIVE {
            ClientProfile::Anniversary => ClientProfile::Era,
            client => client,
        };
        provenance[client.cache_subdir()]["rows"].as_u64().unwrap()
    }

    #[test]
    fn the_file_is_complete_and_sorted() {
        assert!(ITEM_USES.len().is_multiple_of(16));
        assert!(!records().is_empty());
        assert_eq!(records().len() as u64, generated_rows());
        assert!(records().is_sorted_by(|a, b| effect_id(a) < effect_id(b)));
    }

    #[test]
    fn the_search_finds_each_record_and_no_other() {
        for record in records() {
            assert_eq!(item_use(effect_id(record)), decode(record));
        }
        assert_eq!(item_use(0), NO_RECORD);
        assert_eq!(item_use(u32::MAX), NO_RECORD);
    }
}
