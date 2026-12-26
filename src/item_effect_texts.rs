//! Descriptions of the spells of item effects, and of the items that teach a spell.
//! See `docs/specs/tooltip-item-use-line.md`; `tools/gen_item_effect_texts.py` writes the files.

use std::cmp::Ordering;

/// Two tables of `ID<TAB>flag<TAB>text`, sorted by ID.
macro_rules! tables {
    ($client:literal) => {
        const SPELLS: &str = include_str!(concat!(
            "../data/item_effect_texts/",
            $client,
            "-spells.tsv"
        ));
        const LEARN: &str =
            include_str!(concat!("../data/item_effect_texts/", $client, "-learn.tsv"));
    };
}

/// The rows and the curves of the amounts that depend on a level, see `spell_amounts`.
macro_rules! level_amounts {
    ($client:literal) => {
        pub(crate) const AMOUNTS: &str = include_str!(concat!(
            "../data/item_effect_texts/",
            $client,
            "-amounts.tsv"
        ));
        pub(crate) const CURVES: &str = include_str!(concat!(
            "../data/item_effect_texts/",
            $client,
            "-curves.tsv"
        ));
    };
    () => {
        pub(crate) const AMOUNTS: &str = "";
        pub(crate) const CURVES: &str = "";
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

#[cfg(feature = "client-retail")]
level_amounts!("retail");
#[cfg(feature = "client-ptr")]
level_amounts!("ptr");
#[cfg(feature = "client-wowforever")]
level_amounts!("wowforever");
#[cfg(feature = "client-mists")]
level_amounts!("mists");
#[cfg(any(
    feature = "client-wrath",
    feature = "client-era",
    feature = "client-anniversary"
))]
level_amounts!();

/// The description of a spell of an item effect. `$z` and the amounts that depend on a level are
/// not resolved.
pub fn spell_description(spell_id: u32) -> Option<&'static str> {
    row(SPELLS, spell_id).map(|(_, text)| text)
}

/// Whether the spell hides its total cooldown (attribute 6 bit 0).
pub fn hides_total_cooldown(spell_id: u32) -> bool {
    row(SPELLS, spell_id).is_some_and(|(flag, _)| flag == "h")
}

/// The description of an item that teaches a spell, and whether that spell creates an item.
pub fn learn_description(item_id: u32) -> Option<(&'static str, bool)> {
    row(LEARN, item_id).map(|(flag, text)| (text, flag == "c"))
}

/// The flag and the text of the row `id`.
pub(crate) fn row(table: &'static str, id: u32) -> Option<(&'static str, &'static str)> {
    find_line(table, |key| Some(key.parse::<u32>().ok()?.cmp(&id)))?.split_once('\t')
}

/// The text behind the key of a line in a table that is sorted by its keys. `compare` puts a key
/// before or after the wanted one. The search reads the file, so nothing runs at startup.
pub(crate) fn find_line(
    table: &'static str,
    compare: impl Fn(&str) -> Option<Ordering>,
) -> Option<&'static str> {
    let newline = |byte: &u8| *byte == b'\n';
    let bytes = table.as_bytes();
    let (mut low, mut high) = (0, bytes.len());
    while low < high {
        let middle = (low + high) / 2;
        let start = bytes[..middle]
            .iter()
            .rposition(newline)
            .map_or(0, |place| place + 1);
        let end = start + bytes[start..].iter().position(newline)?;
        let (key, rest) = table[start..end].split_once('\t')?;
        match compare(key)? {
            Ordering::Equal => return Some(rest),
            Ordering::Less => low = end + 1,
            Ordering::Greater => high = start,
        }
    }
    None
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

    /// The search needs sorted rows with three fields.
    #[test]
    fn the_files_of_this_client_are_sorted_and_have_no_raw_part() {
        for table in [SPELLS, LEARN] {
            assert!(table.ends_with('\n'));
            let mut last = 0;
            for line in table.lines() {
                let fields: Vec<_> = line.split('\t').collect();
                let id: u32 = fields[0].parse().expect("ID");
                assert!(fields.len() == 3 && id > last, "{line}");
                let is_marked = |place| fields[2][place + 1..].starts_with(['z', '{', '#']);
                assert!(
                    fields[2]
                        .match_indices('$')
                        .all(|(place, _)| is_marked(place)),
                    "{line}"
                );
                last = id;
            }
        }
    }
}
