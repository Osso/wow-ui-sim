//! Channel times of spells, in milliseconds. See `docs/specs/spell-cast-times.md`.

/// Rows of `milliseconds<TAB>spell IDs`, from the client tables.
#[cfg(feature = "client-wrath")]
const TABLE: &str = include_str!("../data/channel_times/wrath.tsv");
#[cfg(feature = "client-mists")]
const TABLE: &str = include_str!("../data/channel_times/mists.tsv");
#[cfg(feature = "client-era")]
const TABLE: &str = include_str!("../data/channel_times/era.tsv");
#[cfg(feature = "client-anniversary")]
const TABLE: &str = include_str!("../data/channel_times/anniversary.tsv");
/// Retail, PTR and Forever have no table: only `A_Admin` starts a channel there.
#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
const TABLE: &str = "";

/// The channel time of `spell_id`; none for a spell without a table row.
pub fn channel_time_ms(spell_id: u32) -> Option<u32> {
    let id = spell_id.to_string();
    TABLE
        .lines()
        .filter_map(|line| line.split_once('\t'))
        .find(|(_, spells)| spells.split(' ').any(|spell| spell == id))
        .map(|(time, _)| time.parse().expect("channel time in milliseconds"))
}
