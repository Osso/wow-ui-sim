//! Descriptions of the spells of item effects, and of the items that teach a spell.
//! See `docs/specs/tooltip-item-use-line.md`; `tools/gen_item_effect_texts.py` writes the files.

use std::cmp::Ordering;

/// Three tables of `ID<TAB>flag<TAB>text`, sorted by ID. A line without a tab belongs to the text before it.
macro_rules! tables {
    ($client:literal) => {
        pub const SPELLS: &str = include_str!(concat!(
            "../../../data/blizzard/item_effect_texts/",
            $client,
            "-spells.tsv"
        ));
        pub const LEARN: &str = include_str!(concat!(
            "../../../data/blizzard/item_effect_texts/",
            $client,
            "-learn.tsv"
        ));
        /// The aura texts of the client with their variables. Same columns, the flag is empty.
        const AURAS: &str = include_str!(concat!(
            "../../../data/blizzard/item_effect_texts/",
            $client,
            "-auras.tsv"
        ));
        pub const AMOUNTS: &str = include_str!(concat!(
            "../../../data/blizzard/item_effect_texts/",
            $client,
            "-amounts.tsv"
        ));
        /// The curves of the amounts that depend on a level, see `spell_amounts`.
        pub const CURVES: &str = include_str!(concat!(
            "../../../data/blizzard/item_effect_texts/",
            $client,
            "-curves.tsv"
        ));
    };
}

#[cfg(feature = "client-retail")]
tables!("retail");
#[cfg(feature = "client-ptr")]
tables!("ptr");
#[cfg(feature = "client-wowforever")]
tables!("wowforever");
#[cfg(feature = "client-mists")]
tables!("mists");
#[cfg(feature = "client-wrath")]
tables!("wrath");
#[cfg(any(feature = "client-era", feature = "client-anniversary"))]
tables!("era");

/// The amounts of a talent by rank, see `spell_amounts::talent_points`. The other clients have none.
pub(crate) const TALENT_POINTS: &str = if cfg!(feature = "client-retail") {
    include_str!("../../../data/blizzard/item_effect_texts/retail-talent-points.tsv")
} else if cfg!(feature = "client-ptr") {
    include_str!("../../../data/blizzard/item_effect_texts/ptr-talent-points.tsv")
} else if cfg!(feature = "client-wowforever") {
    include_str!("../../../data/blizzard/item_effect_texts/wowforever-talent-points.tsv")
} else {
    ""
};

/// The description of a spell of an item effect. `$z` and the amounts that depend on a level are
/// not resolved.
pub fn spell_description(spell_id: u32) -> Option<&'static str> {
    row(SPELLS, spell_id).map(|(_, text)| text)
}

/// The raw `AuraDescription_lang` of the spell. None: it is empty, or the aura is not in the table.
pub fn aura_description(spell_id: u32) -> Option<&'static str> {
    row(AURAS, spell_id).map(|(_, text)| text)
}

/// The flag and the text of the row `id`.
pub fn row(table: &'static str, id: u32) -> Option<(&'static str, &'static str)> {
    find_line(table, |key| Some(key.parse::<u32>().ok()?.cmp(&id)))?.split_once('\t')
}

/// The text behind the key of a line in a table that is sorted by its keys. `compare` puts a key
/// before or after the wanted one. The search reads the file, so nothing runs at startup.
pub(crate) fn find_line(
    table: &'static str,
    compare: impl Fn(&str) -> Option<Ordering>,
) -> Option<&'static str> {
    let (mut low, mut high) = (0, table.len());
    while low < high {
        let middle = (low + high) / 2;
        let start = row_start(table, middle);
        let end = row_end(table, start)?;
        let (key, rest) = table[start..end].split_once('\t')?;
        match compare(key)? {
            Ordering::Equal => return Some(rest),
            Ordering::Less => low = end + 1,
            Ordering::Greater => high = start,
        }
    }
    None
}

/// The start of the row with the byte `place`.
fn row_start(table: &str, place: usize) -> usize {
    let mut breaks = line_breaks(&table.as_bytes()[..place]).rev();
    breaks
        .find(|at| starts_row(table, at + 1))
        .map_or(0, |at| at + 1)
}

/// The place of the line break that ends the row at `start`.
pub fn row_end(table: &str, start: usize) -> Option<usize> {
    line_breaks(&table.as_bytes()[start..])
        .map(|at| start + at)
        .find(|at| starts_row(table, at + 1))
}

fn line_breaks(bytes: &[u8]) -> impl DoubleEndedIterator<Item = usize> + '_ {
    let places = bytes.iter().enumerate();
    places.filter(|(_, byte)| **byte == b'\n').map(|(at, _)| at)
}

/// Whether a row, or the end of the table, is at `at`: the first line of a row has a tab, and the other lines have
/// none.
fn starts_row(table: &str, at: usize) -> bool {
    let rest = &table.as_bytes()[at..];
    let first = rest.iter().find(|byte| matches!(byte, b'\t' | b'\n'));
    rest.is_empty() || first == Some(&b'\t')
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_search_finds_each_row_and_no_other_id() {
        const TABLE: &str = "2\t\tFirst.\n5\th\tSecond – long.\n9\t\tLast.\n";
        assert_eq!(row(TABLE, 2), Some(("", "First.")));
        assert_eq!(row(TABLE, 5), Some(("h", "Second – long.")));
        assert_eq!(row(TABLE, 9), Some(("", "Last.")));
        for absent in [0, 3, 6, 10] {
            assert_eq!(row(TABLE, absent), None);
        }
        assert_eq!(row("", 2), None);
    }

    #[test]
    fn the_curves_of_this_client_are_sorted_by_name() {
        let names: Vec<_> = CURVES.lines().map(|line| line.split('\t').next()).collect();
        assert!(names.is_sorted_by(|before, after| before < after));
        assert!(CURVES.is_empty() || CURVES.ends_with('\n'));
    }
}
