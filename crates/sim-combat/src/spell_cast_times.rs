//! Cast times of spells, in milliseconds, from the tables of each client
//! (`tools/gen_cast_times.py`). See `docs/specs/spell-cast-times.md`.

/// Records of 8 bytes, sorted by spell ID: spell ID and milliseconds, little endian u32.
#[cfg(feature = "client-retail")]
static CAST_TIMES: &[u8] = include_bytes!("../../../data/blizzard/cast_times/retail.bin");
#[cfg(feature = "client-ptr")]
static CAST_TIMES: &[u8] = include_bytes!("../../../data/blizzard/cast_times/ptr.bin");
#[cfg(feature = "client-wowforever")]
static CAST_TIMES: &[u8] = include_bytes!("../../../data/blizzard/cast_times/wowforever.bin");
#[cfg(feature = "client-wrath")]
static CAST_TIMES: &[u8] = include_bytes!("../../../data/blizzard/cast_times/wrath.bin");
#[cfg(feature = "client-mists")]
static CAST_TIMES: &[u8] = include_bytes!("../../../data/blizzard/cast_times/mists.bin");
#[cfg(any(feature = "client-era", feature = "client-anniversary"))]
static CAST_TIMES: &[u8] = include_bytes!("../../../data/blizzard/cast_times/era.bin");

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
pub fn player_cast_time_ms(sim: &crate::lua_api::SimState, spell_id: u32) -> i32 {
    crate::spell_amounts::growing_cast_time_ms(spell_id, sim.player.level)
        .unwrap_or_else(|| cast_time_ms(spell_id))
}

/// The times that change with the level of the caster.
#[cfg(feature = "client-wrath")]
static LEVEL_TIMES: &str = include_str!("../../../data/blizzard/cast_times/wrath-level.tsv");
#[cfg(any(feature = "client-era", feature = "client-anniversary"))]
static LEVEL_TIMES: &str = include_str!("../../../data/blizzard/cast_times/era-level.tsv");

/// INFERRED: base, plus the change for each level of the caster, but not below the minimum.
/// `5125 - 125 * level` is 5 seconds at level 1.
#[cfg(any(
    feature = "client-wrath",
    feature = "client-era",
    feature = "client-anniversary"
))]
fn level_cast_time_ms(spell_id: u32, level: i32) -> Option<i32> {
    use std::collections::HashMap;
    static TIMES: std::sync::LazyLock<HashMap<u32, [i32; 3]>> = std::sync::LazyLock::new(|| {
        let rows = LEVEL_TIMES.lines().filter(|line| !line.starts_with('#'));
        rows.flat_map(|row| {
            let mut fields = row.split('\t');
            let time = [(); 3].map(|()| fields.next().unwrap().parse().unwrap());
            let spells = fields.next().unwrap().split(' ');
            spells.map(move |spell| (spell.parse().unwrap(), time))
        })
        .collect()
    });
    let [base, per_level, minimum] = TIMES.get(&spell_id)?;
    Some((base + per_level * level).max(*minimum))
}

/// The cast time for the player. On these clients some times fall with the level.
#[cfg(any(
    feature = "client-wrath",
    feature = "client-era",
    feature = "client-anniversary"
))]
pub fn player_cast_time_ms(sim: &crate::lua_api::SimState, spell_id: u32) -> i32 {
    level_cast_time_ms(spell_id, sim.player.level).unwrap_or_else(|| cast_time_ms(spell_id))
}

#[cfg(not(any(
    feature = "client-wrath",
    feature = "client-mists",
    feature = "client-era",
    feature = "client-anniversary"
)))]
pub fn player_cast_time_ms(_sim: &crate::lua_api::SimState, spell_id: u32) -> i32 {
    cast_time_ms(spell_id)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::client_profile::{ACTIVE, ClientProfile};

    /// The record count that the generator wrote, so that a cut file fails here.
    fn generated_rows() -> u64 {
        let provenance = include_str!("../../../data/blizzard/cast_times/provenance.json");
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

    /// Rough Bronze Leggings (2668): 12500, -250 for each level, 5000.
    #[cfg(feature = "client-wrath")]
    #[test]
    fn a_time_falls_with_the_level_to_its_minimum() {
        assert_eq!(level_cast_time_ms(2668, 1), Some(12_250));
        assert_eq!(level_cast_time_ms(2668, 30), Some(5000));
        assert_eq!(level_cast_time_ms(2668, 80), Some(5000));
        assert_eq!(level_cast_time_ms(8690, 80), None, "Hearthstone");
    }

    /// Copper Chain Pants (2662): `SpellCastTimes` row 33 is 5125, -125 for each level, 3000.
    #[cfg(any(feature = "client-era", feature = "client-anniversary"))]
    #[test]
    fn a_time_falls_with_the_level_to_its_minimum() {
        assert_eq!(level_cast_time_ms(2662, 1), Some(5000));
        assert_eq!(level_cast_time_ms(2662, 17), Some(3000));
        assert_eq!(level_cast_time_ms(2662, 60), Some(3000));
        assert_eq!(level_cast_time_ms(8690, 60), None, "Hearthstone");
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
