//! The rules of the cast row of a spell tooltip, from the tables of each client
//! (`tools/gen_spell_cast_rows.py`). See `docs/specs/tooltip-spell-composition.md`.

/// Records of 4 bytes, sorted by spell ID: `spell ID << 8 | flags`, little endian u32.
#[cfg(feature = "client-retail")]
static CAST_ROWS: &[u8] = include_bytes!("../data/spell_cast_rows/retail.bin");
#[cfg(feature = "client-ptr")]
static CAST_ROWS: &[u8] = include_bytes!("../data/spell_cast_rows/ptr.bin");
#[cfg(feature = "client-wowforever")]
static CAST_ROWS: &[u8] = include_bytes!("../data/spell_cast_rows/wowforever.bin");
#[cfg(feature = "client-wrath")]
static CAST_ROWS: &[u8] = include_bytes!("../data/spell_cast_rows/wrath.bin");
#[cfg(feature = "client-mists")]
static CAST_ROWS: &[u8] = include_bytes!("../data/spell_cast_rows/mists.bin");
#[cfg(any(feature = "client-era", feature = "client-anniversary"))]
static CAST_ROWS: &[u8] = include_bytes!("../data/spell_cast_rows/era.bin");

/// One rule. The values are those of the generator.
#[derive(Clone, Copy, Debug)]
#[repr(u8)]
pub enum CastRowRule {
    /// A passive, trade skill or attack spell. The clients of Retail have a `Passive` row for the first one.
    NoRow = 1,
    Channel = 2,
    NextSwing = 4,
    NextRanged = 8,
    NoCooldownText = 16,
    NoCastText = 32,
    /// The client data does not give the cast text.
    NoCastData = 64,
    NegativeTime = 128,
}

#[derive(Clone, Copy, Debug)]
pub struct CastRowRules(u8);

impl CastRowRules {
    pub fn has(self, rule: CastRowRule) -> bool {
        self.0 & rule as u8 != 0
    }
}

fn records() -> &'static [[u8; 4]] {
    CAST_ROWS.as_chunks().0
}

fn decode(record: &[u8; 4]) -> (u32, u8) {
    let value = u32::from_le_bytes(*record);
    (value >> 8, value as u8)
}

/// The rules of the spell; none for a spell without a record.
pub fn cast_row_rules(spell_id: u32) -> CastRowRules {
    let records = records();
    let found = records.binary_search_by_key(&spell_id, |record| decode(record).0);
    CastRowRules(found.map_or(0, |index| decode(&records[index]).1))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::client_profile::{ACTIVE, ClientProfile};

    /// The record count that the generator wrote, so that a cut file fails here.
    fn generated_rows() -> u64 {
        let provenance = include_str!("../data/spell_cast_rows/provenance.json");
        let provenance: serde_json::Value = serde_json::from_str(provenance).unwrap();
        let client = match ACTIVE {
            ClientProfile::Anniversary => ClientProfile::Era,
            client => client,
        };
        provenance[client.cache_subdir()]["rows"].as_u64().unwrap()
    }

    #[test]
    fn the_file_is_complete_and_sorted() {
        assert!(CAST_ROWS.len().is_multiple_of(4));
        assert_eq!(records().len() as u64, generated_rows());
        assert!(records().is_sorted_by(|a, b| decode(a).0 < decode(b).0));
        assert!(records().iter().all(|record| decode(record).1 != 0));
    }

    #[test]
    fn the_search_finds_known_spells() {
        assert!(
            cast_row_rules(605).has(CastRowRule::Channel),
            "Mind Control"
        );
        assert!(cast_row_rules(6603).has(CastRowRule::NoRow), "Attack");
        assert_eq!(cast_row_rules(133).0, 0, "Fireball");
    }
}
