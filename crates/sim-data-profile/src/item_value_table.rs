//! Weapons, armor and resistances of the items of the active client, written by `tools/gen_item_values.py`.
//! That file has the layout. Lookups search the bytes; nothing is loaded at start.

use crate::sorted_entries::{Entries, f32_at, i16_at, i32_at, u16_at, u32_at};

#[cfg(all(feature = "profile-retail", not(feature = "client-ptr")))]
static CLIENT_BYTES: &[u8] = include_bytes!("../data/blizzard/item_values_retail.bin");
#[cfg(feature = "client-ptr")]
static CLIENT_BYTES: &[u8] = include_bytes!("../data/blizzard/item_values_ptr.bin");
#[cfg(feature = "client-wowforever")]
static CLIENT_BYTES: &[u8] = include_bytes!("../data/blizzard/item_values_wowforever.bin");
#[cfg(feature = "client-mists")]
static CLIENT_BYTES: &[u8] = include_bytes!("../data/blizzard/item_values_mists.bin");
#[cfg(feature = "client-wrath")]
static CLIENT_BYTES: &[u8] = include_bytes!("../data/blizzard/item_values_wrath.bin");
// The Anniversary client is the same 1.15.9 product and build as Era.
#[cfg(any(feature = "client-era", feature = "client-anniversary"))]
static CLIENT_BYTES: &[u8] = include_bytes!("../data/blizzard/item_values_era.bin");

/// The sections before the tables by level, and the length of an entry.
const WEAPONS: usize = 0;
const MODIFIERS: usize = 1;
const ROW_DAMAGES: usize = 2;
const ROW_ARMOR: usize = 3;
const ROW_RESISTANCES: usize = 4;
const STAT_LISTS: usize = 5;
const STAT_KINDS: usize = 6;
const STAT_ALLOCATIONS: usize = 7;
const STAT_AMOUNTS: usize = 8;
const ITEM_STRIDES: [usize; 9] = [10, 8, 10, 6, 14, 8, 5, 4, 4];

const CASTER: u8 = 1;
const REDUCED: u8 = 2;

/// The tables by item level, in the order of the file. `ArmorLocation` has inventory types as levels.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LevelTable {
    DamageOneHand,
    DamageOneHandCaster,
    DamageTwoHand,
    DamageTwoHandCaster,
    DamageRanged,
    DamageThrown,
    DamageWand,
    DamageAmmo,
    ArmorTotal,
    ArmorQuality,
    ArmorShield,
    ArmorLocation,
    ShieldBlock,
    /// The slot groups 0 to 4 of Epic, then of Superior and Good.
    StatBudget,
    SocketCost,
    /// Armor, weapons, trinkets, jewelry.
    RatingFactor,
    StaminaFactor,
    /// Retail and PTR: profession tools and accessories of Epic, then of Superior and Good.
    ProfessionBudget,
}

/// The numbers of one entry of each `LevelTable`.
const LEVEL_COLUMNS: [usize; 18] = [7, 7, 7, 7, 7, 7, 7, 7, 4, 7, 7, 4, 5, 15, 1, 4, 4, 6];

/// The `ItemSparse` values of a weapon.
#[derive(Debug, PartialEq)]
pub struct WeaponRow {
    pub delay_ms: u16,
    pub variance: f32,
    pub school: u8,
    /// `Flags_1` 0x200.
    pub is_caster: bool,
    /// `Flags_4` 0x100: Forever lowers the damage per second.
    pub is_reduced: bool,
}

/// One damage of an item row; `place` is from 0.
#[derive(Debug, PartialEq, Eq)]
pub struct RowDamage {
    pub place: u8,
    pub minimum: u16,
    pub maximum: u16,
    pub school: u8,
}

/// A stat of an item row.
#[derive(Debug, PartialEq)]
pub struct RowStat {
    pub kind: u8,
    /// The part of the cost of a socket that it pays.
    pub socket_share: f32,
    /// The part of the budget, in 1/10000. 0 on the clients that do not read it.
    pub allocation: i32,
    /// The finished number. 0 on Retail, PTR and Forever, whose rows do not have it.
    pub amount: i32,
}

#[derive(Clone, Copy)]
pub struct ItemValueTable {
    bytes: &'static [u8],
}

/// The table of the active client.
pub fn client_table() -> ItemValueTable {
    ItemValueTable {
        bytes: CLIENT_BYTES,
    }
}

impl ItemValueTable {
    pub fn weapon(self, id: u32) -> Option<WeaponRow> {
        let entry = self.section(WEAPONS).first(id)?;
        Some(WeaponRow {
            delay_ms: u16_at(entry, 4),
            variance: f32::from(u16_at(entry, 6)) / 100.0,
            school: entry[8],
            is_caster: entry[9] & CASTER != 0,
            is_reduced: entry[9] & REDUCED != 0,
        })
    }

    /// `QualityModifier`; 0 if the item has none.
    pub fn modifier(self, id: u32) -> f32 {
        let entry = self.section(MODIFIERS).first(id);
        entry.map_or(0.0, |entry| f32_at(entry, 4))
    }

    pub fn row_damages(self, id: u32) -> impl Iterator<Item = RowDamage> {
        let entries = self.section(ROW_DAMAGES).with_id(id);
        entries.map(|entry| RowDamage {
            minimum: u16_at(entry, 4),
            maximum: u16_at(entry, 6),
            place: entry[8],
            school: entry[9],
        })
    }

    pub fn row_armor(self, id: u32) -> Option<i16> {
        let entry = self.section(ROW_ARMOR).first(id)?;
        Some(i16_at(entry, 4))
    }

    /// Arcane, fire, nature, frost and shadow.
    pub fn row_resistances(self, id: u32) -> Option<[i16; 5]> {
        let entry = self.section(ROW_RESISTANCES).first(id)?;
        Some(std::array::from_fn(|place| i16_at(entry, 4 + place * 2)))
    }

    /// The stats of the item in the order of the row.
    pub fn stats(self, id: u32) -> impl Iterator<Item = RowStat> {
        let list = self.section(STAT_LISTS).first(id);
        let list = list.map_or(0, |entry| u32_at(entry, 4)) as usize;
        let (first, count) = (list / 16, list % 16);
        let kinds = self.section(STAT_KINDS);
        let allocations = self.section(STAT_ALLOCATIONS);
        let amounts = self.section(STAT_AMOUNTS);
        let number = |section: Entries, place: usize| {
            let has_numbers = section.count != 0;
            has_numbers.then(|| i32_at(section.entry(place), 0))
        };
        (first..first + count).map(move |place| RowStat {
            kind: kinds.entry(place)[0],
            socket_share: f32_at(kinds.entry(place), 1),
            allocation: number(allocations, place).unwrap_or_default(),
            amount: number(amounts, place).unwrap_or_default(),
        })
    }

    /// The last level of the table; 0 if the client has no such table.
    pub fn last_level(self, table: LevelTable) -> u32 {
        self.level_section(table).count as u32
    }

    /// The number of a level and a column from 0.
    pub fn level_value(self, table: LevelTable, level: u32, column: usize) -> Option<f32> {
        let section = self.level_section(table);
        let place = (level as usize).checked_sub(1)?;
        let is_inside = place < section.count && column < LEVEL_COLUMNS[table as usize];
        is_inside.then(|| f32_at(section.entry(place), column * 4))
    }

    fn level_section(self, table: LevelTable) -> Entries {
        self.section(ITEM_STRIDES.len() + table as usize)
    }

    /// Each section is behind its number of entries.
    fn section(self, wanted: usize) -> Entries {
        let columns = LEVEL_COLUMNS.iter().map(|columns| columns * 4);
        let strides = ITEM_STRIDES.into_iter().chain(columns);
        let mut start = 0;
        for (number, stride) in strides.enumerate() {
            let section = Entries {
                bytes: self.bytes,
                start: start + 4,
                stride,
                count: u32_at(self.bytes, start) as usize,
            };
            if number == wanted {
                return section;
            }
            start = section.end();
        }
        unreachable!("the file has no section {wanted}")
    }
}

#[cfg(test)]
mod tests;
