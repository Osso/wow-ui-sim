//! The range of a spell in its tooltip and the rules of its cost line, from the tables of each client
//! (`tools/gen_spell_ranges.py`, which has the layout). See `docs/specs/spell-tooltip-cost.md`.

#[cfg(feature = "client-retail")]
static CLIENT_BYTES: &[u8] = include_bytes!("../data/spell_ranges/retail.bin");
#[cfg(feature = "client-ptr")]
static CLIENT_BYTES: &[u8] = include_bytes!("../data/spell_ranges/ptr.bin");
#[cfg(feature = "client-wowforever")]
static CLIENT_BYTES: &[u8] = include_bytes!("../data/spell_ranges/wowforever.bin");
#[cfg(feature = "client-wrath")]
static CLIENT_BYTES: &[u8] = include_bytes!("../data/spell_ranges/wrath.bin");
#[cfg(feature = "client-mists")]
static CLIENT_BYTES: &[u8] = include_bytes!("../data/spell_ranges/mists.bin");
#[cfg(any(feature = "client-era", feature = "client-anniversary"))]
static CLIENT_BYTES: &[u8] = include_bytes!("../data/spell_ranges/era.bin");

const HEADER_BYTES: usize = 8;
const RECORD_BYTES: usize = 4;
const SET_BYTES: usize = 10;
/// The low bits of a record.
const SET_BITS: u32 = 11;

/// One rule. The values are those of the generator.
#[derive(Clone, Copy, Debug)]
#[repr(u16)]
pub enum SpellRangeRule {
    Melee = 1,
    HidesCost = 2,
    UsesAllPower = 4,
}

/// Whole yards. A range with a maximum of 0 has no text.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct YardRange {
    pub minimum: u16,
    pub maximum: u16,
}

impl YardRange {
    /// The generator cuts larger maxima to this one.
    pub fn is_unlimited(self) -> bool {
        self.maximum == 50_000
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct SpellRange {
    rules: u16,
    pub hostile: YardRange,
    pub friendly: YardRange,
}

impl SpellRange {
    pub fn has(&self, rule: SpellRangeRule) -> bool {
        self.rules & rule as u16 != 0
    }
}

fn records() -> &'static [[u8; RECORD_BYTES]] {
    let (count, _) = CLIENT_BYTES.split_first_chunk().unwrap();
    let count = u32::from_le_bytes(*count) as usize;
    let bytes = &CLIENT_BYTES[HEADER_BYTES..HEADER_BYTES + count * RECORD_BYTES];
    bytes.as_chunks().0
}

fn sets() -> &'static [[u8; SET_BYTES]] {
    let start = HEADER_BYTES + records().len() * RECORD_BYTES;
    CLIENT_BYTES[start..].as_chunks().0
}

fn decode_set(set: &[u8; SET_BYTES]) -> SpellRange {
    let word = |index: usize| u16::from_le_bytes([set[2 * index], set[2 * index + 1]]);
    let range = |index| YardRange {
        minimum: word(index),
        maximum: word(index + 1),
    };
    SpellRange {
        rules: word(0),
        hostile: range(1),
        friendly: range(3),
    }
}

/// The range and the rules of the spell; nothing of both for a spell without a record.
pub fn spell_range(spell_id: u32) -> SpellRange {
    let records = records();
    let spell_of = |record: &[u8; RECORD_BYTES]| u32::from_le_bytes(*record) >> SET_BITS;
    let Ok(position) = records.binary_search_by_key(&spell_id, spell_of) else {
        return SpellRange::default();
    };
    let set = u32::from_le_bytes(records[position]) & ((1 << SET_BITS) - 1);
    decode_set(&sets()[set as usize])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_file_is_complete_and_sorted() {
        let (_, header) = CLIENT_BYTES.split_at(4);
        let set_count = u32::from_le_bytes(*header.first_chunk().unwrap()) as usize;
        assert_eq!(sets().len(), set_count);
        let bytes = HEADER_BYTES + records().len() * RECORD_BYTES + set_count * SET_BYTES;
        assert_eq!(CLIENT_BYTES.len(), bytes);
        assert!(records().is_sorted_by_key(|record| u32::from_le_bytes(*record)));
    }

    #[test]
    fn the_ranges_are_those_of_the_client() {
        let charge = YardRange {
            minimum: 8,
            maximum: 25,
        };
        assert_eq!(spell_range(100).hostile, charge);
        assert!(spell_range(408).has(SpellRangeRule::Melee), "Kidney Shot");
        assert_eq!(spell_range(1454).hostile, YardRange::default(), "Life Tap");
        assert!(spell_range(5003).has(SpellRangeRule::UsesAllPower));
        assert!(!spell_range(133).has(SpellRangeRule::HidesCost), "Fireball");
        assert_eq!(spell_range(999_999_999).hostile, YardRange::default());
    }
}
