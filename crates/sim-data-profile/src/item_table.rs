//! The full item table of the active client, written by `tools/gen_item_catalog.py`.
//! That file has the layout. Lookups search the bytes; nothing is loaded at start.

const HEADER_BYTES: usize = 8;
const RECORD_BYTES: usize = 33;
const ITEM_ONLY_BYTES: usize = 11;

#[cfg(all(feature = "profile-retail", not(feature = "client-ptr")))]
static CLIENT_BYTES: Option<&[u8]> = Some(include_bytes!("../data/items_retail.bin"));
#[cfg(feature = "client-ptr")]
static CLIENT_BYTES: Option<&[u8]> = Some(include_bytes!("../data/items_ptr.bin"));
#[cfg(feature = "client-wowforever")]
static CLIENT_BYTES: Option<&[u8]> = Some(include_bytes!("../data/items_wowforever.bin"));
#[cfg(feature = "client-mists")]
static CLIENT_BYTES: Option<&[u8]> = Some(include_bytes!("../data/items_mists.bin"));
#[cfg(feature = "client-wrath")]
static CLIENT_BYTES: Option<&[u8]> = Some(include_bytes!("../data/items_wrath.bin"));
#[cfg(feature = "client-era")]
static CLIENT_BYTES: Option<&[u8]> = Some(include_bytes!("../data/items_era.bin"));
// Anniversary has no table yet: which build it follows is an open decision.
#[cfg(not(any(
    feature = "profile-retail",
    feature = "client-ptr",
    feature = "client-wowforever",
    feature = "client-mists",
    feature = "client-wrath",
    feature = "client-era"
)))]
static CLIENT_BYTES: Option<&[u8]> = None;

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

/// The table of the active client; `None` if the client has no table.
pub fn client_table() -> Option<ItemTable> {
    CLIENT_BYTES.map(|bytes| ItemTable { bytes })
}

impl ItemTable {
    pub fn row(self, id: u32) -> Option<ItemRow> {
        self.find(HEADER_BYTES, RECORD_BYTES, self.record_count(), id)
            .map(|record| self.read_row(record))
    }

    /// The client has an `Item` row but no `ItemSparse` row for the ID.
    pub fn item_only_row(self, id: u32) -> Option<ItemOnlyRow> {
        let (start, count) = (self.item_only_start(), self.item_only_count());
        self.find(start, ITEM_ONLY_BYTES, count, id)
            .map(|entry| ItemOnlyRow {
                icon: self.u32_at(entry + 4),
                inventory_type: self.bytes[entry + 8],
                class: self.bytes[entry + 9],
                subclass: self.bytes[entry + 10],
            })
    }

    fn read_row(self, record: usize) -> ItemRow {
        let byte = |offset: usize| self.bytes[record + offset];
        ItemRow {
            name: self.name(self.u32_at(record + 4) as usize, usize::from(byte(32))),
            icon: self.u32_at(record + 8),
            sell_price: self.u32_at(record + 12),
            stackable: self.u32_at(record + 16),
            item_level: self.u16_at(record + 20),
            required_level: self.u16_at(record + 22),
            item_set: self.u16_at(record + 24),
            quality: byte(26),
            bonding: byte(27),
            inventory_type: byte(28),
            expansion_id: byte(29),
            class: byte(30),
            subclass: byte(31),
        }
    }

    fn name(self, offset: usize, length: usize) -> &'static str {
        let start = self.item_only_start() + self.item_only_count() * ITEM_ONLY_BYTES + offset;
        std::str::from_utf8(&self.bytes[start..start + length]).expect("item names are UTF-8")
    }

    /// Byte offset of the entry with the ID. Entries begin with their ID and are sorted by it.
    fn find(self, start: usize, stride: usize, count: usize, id: u32) -> Option<usize> {
        let (mut low, mut high) = (0, count);
        while low < high {
            let middle = low + (high - low) / 2;
            let entry = start + middle * stride;
            match self.u32_at(entry).cmp(&id) {
                std::cmp::Ordering::Less => low = middle + 1,
                std::cmp::Ordering::Greater => high = middle,
                std::cmp::Ordering::Equal => return Some(entry),
            }
        }
        None
    }

    fn record_count(self) -> usize {
        self.u32_at(0) as usize
    }

    fn item_only_count(self) -> usize {
        self.u32_at(4) as usize
    }

    fn item_only_start(self) -> usize {
        HEADER_BYTES + self.record_count() * RECORD_BYTES
    }

    fn u32_at(self, offset: usize) -> u32 {
        let bytes = &self.bytes[offset..offset + 4];
        u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]])
    }

    fn u16_at(self, offset: usize) -> u16 {
        u16::from_le_bytes([self.bytes[offset], self.bytes[offset + 1]])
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
