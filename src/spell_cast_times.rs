//! Cast times of spells, in milliseconds, from the tables of each client
//! (`tools/gen_cast_times.py`). See `docs/specs/spell-cast-times.md`.

/// Records of 8 bytes, sorted by spell ID: spell ID and milliseconds, little endian u32.
#[cfg(feature = "client-retail")]
static CAST_TIMES: &[u8] = include_bytes!("../data/cast_times/retail.bin");
#[cfg(feature = "client-ptr")]
static CAST_TIMES: &[u8] = include_bytes!("../data/cast_times/ptr.bin");
#[cfg(feature = "client-wowforever")]
static CAST_TIMES: &[u8] = include_bytes!("../data/cast_times/wowforever.bin");
#[cfg(feature = "client-wrath")]
static CAST_TIMES: &[u8] = include_bytes!("../data/cast_times/wrath.bin");
#[cfg(feature = "client-mists")]
static CAST_TIMES: &[u8] = include_bytes!("../data/cast_times/mists.bin");
#[cfg(any(feature = "client-era", feature = "client-anniversary"))]
static CAST_TIMES: &[u8] = include_bytes!("../data/cast_times/era.bin");

fn records() -> &'static [[u8; 8]] {
    CAST_TIMES.as_chunks().0
}

fn decode(&[a, b, c, d, e, f, g, h]: &[u8; 8]) -> (u32, i32) {
    (
        u32::from_le_bytes([a, b, c, d]),
        i32::from_le_bytes([e, f, g, h]),
    )
}

/// The cast time of `spell_id`; 0 for a spell without a record.
pub fn cast_time_ms(spell_id: u32) -> i32 {
    let records = records();
    records
        .binary_search_by_key(&spell_id, |record| decode(record).0)
        .map_or(0, |index| decode(&records[index]).1)
}

/// The cast time for the player. On Mists some times grow with the level.
#[cfg(feature = "client-mists")]
pub(crate) fn player_cast_time_ms(sim: &crate::lua_api::SimState, spell_id: u32) -> i32 {
    crate::spell_amounts::growing_cast_time_ms(spell_id, sim.player.level)
        .unwrap_or_else(|| cast_time_ms(spell_id))
}

#[cfg(not(feature = "client-mists"))]
pub(crate) fn player_cast_time_ms(_sim: &crate::lua_api::SimState, spell_id: u32) -> i32 {
    cast_time_ms(spell_id)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::client_profile::{ACTIVE, ClientProfile};

    /// The record count that the generator wrote, so that a cut file fails here.
    fn generated_rows() -> u64 {
        let provenance = include_str!("../data/cast_times/provenance.json");
        let provenance: serde_json::Value = serde_json::from_str(provenance).unwrap();
        let client = match ACTIVE {
            ClientProfile::Anniversary => ClientProfile::Era,
            client => client,
        };
        provenance[client.cache_subdir()]["rows"].as_u64().unwrap()
    }

    #[test]
    fn the_file_is_complete_and_sorted() {
        assert!(CAST_TIMES.len().is_multiple_of(8));
        assert!(!records().is_empty());
        assert_eq!(records().len() as u64, generated_rows());
        assert!(records().is_sorted_by(|a, b| decode(a).0 < decode(b).0));
        assert!(records().iter().all(|record| decode(record).1 > 0));
    }

    #[test]
    fn the_search_finds_known_spells() {
        assert_eq!(cast_time_ms(8690), 10_000, "Hearthstone");
        assert_eq!(cast_time_ms(0), 0);
        assert_eq!(cast_time_ms(u32::MAX), 0);
    }

    #[test]
    fn the_search_finds_each_record() {
        for (spell, milliseconds) in records().iter().map(decode) {
            assert_eq!(cast_time_ms(spell), milliseconds, "{spell}");
        }
    }
}
