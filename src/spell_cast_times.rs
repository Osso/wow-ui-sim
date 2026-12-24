//! Cast times of spells, in milliseconds, from the tables of each client
//! (`tools/gen_cast_times.py`). See `docs/specs/spell-cast-times.md`.

/// (spell ID, milliseconds), sorted by spell ID.
#[cfg(feature = "client-retail")]
static CAST_TIMES: &[(u32, i32)] = include!("../data/cast_times/retail.rs");
#[cfg(feature = "client-ptr")]
static CAST_TIMES: &[(u32, i32)] = include!("../data/cast_times/ptr.rs");
#[cfg(feature = "client-wowforever")]
static CAST_TIMES: &[(u32, i32)] = include!("../data/cast_times/wowforever.rs");
#[cfg(feature = "client-wrath")]
static CAST_TIMES: &[(u32, i32)] = include!("../data/cast_times/wrath.rs");
#[cfg(feature = "client-mists")]
static CAST_TIMES: &[(u32, i32)] = include!("../data/cast_times/mists.rs");
#[cfg(feature = "client-era")]
static CAST_TIMES: &[(u32, i32)] = include!("../data/cast_times/era.rs");
#[cfg(feature = "client-anniversary")]
static CAST_TIMES: &[(u32, i32)] = include!("../data/cast_times/anniversary.rs");

/// The cast time of `spell_id`; 0 for a spell without a table row.
pub fn cast_time_ms(spell_id: u32) -> i32 {
    CAST_TIMES
        .binary_search_by_key(&spell_id, |&(id, _)| id)
        .map_or(0, |row| CAST_TIMES[row].1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_search_finds_each_row() {
        assert!(CAST_TIMES.is_sorted_by(|a, b| a.0 < b.0));
        assert_eq!(cast_time_ms(8690), 10_000, "Hearthstone");
        assert_eq!(cast_time_ms(0), 0);
    }
}
