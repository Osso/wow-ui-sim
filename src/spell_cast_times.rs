//! Cast times of spells, in milliseconds.
//!
//! The Classic clients read the client tables (`tools/gen_classic_cast_times.py`).
//! See `docs/specs/spell-cast-times.md`.

use std::collections::HashMap;
use std::sync::LazyLock;

/// Rows of `milliseconds<TAB>spell IDs`.
#[cfg(feature = "client-wrath")]
const TABLE: &str = include_str!("../data/cast_times/wrath.tsv");
#[cfg(feature = "client-mists")]
const TABLE: &str = include_str!("../data/cast_times/mists.tsv");
#[cfg(feature = "client-era")]
const TABLE: &str = include_str!("../data/cast_times/era.tsv");
#[cfg(feature = "client-anniversary")]
const TABLE: &str = include_str!("../data/cast_times/anniversary.tsv");
/// Retail, PTR and Forever have no generated table: only Flash of Light, Holy
/// Light and Redemption have a cast time.
#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
const TABLE: &str = "1500\t19750\n2500\t82326\n10000\t7328\n";

/// False on the clients with the short list.
pub const HAS_CLIENT_TABLE: bool = !cfg!(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
));

static CAST_TIMES: LazyLock<HashMap<u32, i32>> = LazyLock::new(|| {
    TABLE
        .lines()
        .filter(|line| !line.starts_with('#'))
        .flat_map(parse_row)
        .collect()
});

fn parse_row(row: &'static str) -> impl Iterator<Item = (u32, i32)> {
    let (time, spells) = row.split_once('\t').expect("time and spell columns");
    let time = time.parse().expect("cast time in milliseconds");
    spells
        .split(' ')
        .map(move |id| (id.parse().expect("spell ID"), time))
}

/// The cast time of `spell_id`; 0 for a spell without a table row.
pub fn cast_time_ms(spell_id: u32) -> i32 {
    CAST_TIMES.get(&spell_id).copied().unwrap_or(0)
}
