//! Descriptions of the spells of item effects, and of the items that teach a spell.
//! See `docs/specs/tooltip-item-use-line.md`; `tools/gen_item_effect_texts.py` writes the files.

use std::cmp::Ordering;

/// Three tables of `ID<TAB>flag<TAB>text`, sorted by ID. A line without a tab belongs to the text before it.
macro_rules! tables {
    ($client:literal) => {
        const SPELLS: &str = include_str!(concat!(
            "../data/item_effect_texts/",
            $client,
            "-spells.tsv"
        ));
        const LEARN: &str =
            include_str!(concat!("../data/item_effect_texts/", $client, "-learn.tsv"));
        /// The aura texts of the client with their variables. Same columns, the flag is empty.
        const AURAS: &str =
            include_str!(concat!("../data/item_effect_texts/", $client, "-auras.tsv"));
        pub(crate) const AMOUNTS: &str = include_str!(concat!(
            "../data/item_effect_texts/",
            $client,
            "-amounts.tsv"
        ));
        /// The curves of the amounts that depend on a level, see `spell_amounts`.
        pub(crate) const CURVES: &str = include_str!(concat!(
            "../data/item_effect_texts/",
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
    include_str!("../data/item_effect_texts/retail-talent-points.tsv")
} else if cfg!(feature = "client-ptr") {
    include_str!("../data/item_effect_texts/ptr-talent-points.tsv")
} else if cfg!(feature = "client-wowforever") {
    include_str!("../data/item_effect_texts/wowforever-talent-points.tsv")
} else {
    ""
};

/// The description of a spell of an item effect. `$z` and the amounts that depend on a level are
/// not resolved.
pub fn spell_description(spell_id: u32) -> Option<&'static str> {
    row(SPELLS, spell_id).map(|(_, text)| text)
}

/// The raw `AuraDescription_lang` of the spell. None: it is empty, or the aura is not in the table.
pub(crate) fn aura_description(spell_id: u32) -> Option<&'static str> {
    row(AURAS, spell_id).map(|(_, text)| text)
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
fn row_end(table: &str, start: usize) -> Option<usize> {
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
    #[cfg(any(
        feature = "client-wrath",
        feature = "client-era",
        feature = "client-anniversary"
    ))]
    use crate::spell_description_resolver::resolve_spell_description;

    /// The rows of a table, by the rule of the search.
    fn rows(table: &'static str) -> impl Iterator<Item = &'static str> {
        let mut start = 0;
        std::iter::from_fn(move || {
            let end = row_end(table, start)?;
            let row = &table[start..end];
            start = end + 1;
            Some(row)
        })
    }

    #[test]
    fn a_text_keeps_its_line_breaks() {
        const TABLE: &str = "2\t\tFirst.\r\n\r\nSecond.\n5\th\t\r\nThird\n\n9\t\tLast.\n5 x\n";
        assert_eq!(row(TABLE, 2), Some(("", "First.\r\n\r\nSecond.")));
        assert_eq!(row(TABLE, 5), Some(("h", "\r\nThird\n")));
        assert_eq!(row(TABLE, 9), Some(("", "Last.\n5 x")));
        assert_eq!(row(TABLE, 7), None);
        assert_eq!(rows(TABLE).count(), 3);
    }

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

    /// The raw tokens that stay in the client too: the spell does not define their variable.
    #[cfg(feature = "client-wrath")]
    const FAILURES: &[(u32, &[&str])] =
        &[(66109, &["$<funny>", "$<maybe>", "$<storm>${$<storm>}.2"])];
    #[cfg(any(feature = "client-era", feature = "client-anniversary"))]
    const FAILURES: &[(u32, &[&str])] = &[
        (974, &["$<heal>"]),
        (1329, &["$<percent>"]),
        (
            469059,
            &[
                "$<power>*$m1/100${$<power>*$m1/100}",
                "$<power>*$M1/100${$<power>*$M1/100}",
            ],
        ),
    ];

    /// The text without the tokens of `FAILURES`, which must be in it.
    #[cfg(any(
        feature = "client-wrath",
        feature = "client-era",
        feature = "client-anniversary"
    ))]
    fn without_failures(id: u32, text: String) -> String {
        let failure = FAILURES.iter().find(|(spell, _)| *spell == id);
        let tokens = failure.map_or(&[][..], |(_, tokens)| tokens);
        tokens.iter().fold(text, |text, token| {
            assert!(text.contains(token), "{id} without {token}: {text}");
            text.replacen(token, "", 1)
        })
    }

    /// The generator leaves out each text of these clients with a value that the simulator does not have.
    #[cfg(any(
        feature = "client-wrath",
        feature = "client-era",
        feature = "client-anniversary"
    ))]
    #[test]
    fn no_text_shows_a_raw_variable() {
        const NAMES: [&str; 8] = ["AP", "RAP", "SP", "SPH", "MW", "MWB", "MWS", "mw"];
        let mut sim = crate::lua_api::state::SimState::default();
        for has_items in [true, false] {
            if !has_items {
                sim.player.equipped_items.clear();
            }
            for (id, _) in FAILURES {
                assert!(row(SPELLS, *id).is_some(), "{id}");
            }
            let raw: Vec<_> = rows(SPELLS)
                .map(|row| row.split_once('\t').unwrap().0.parse().unwrap())
                .map(|id| (id, resolve_spell_description(&sim, id)))
                .map(|(id, text)| (id, without_failures(id, text)))
                .filter(|(_, text)| {
                    let mut words = text.split(|letter: char| !letter.is_ascii_alphanumeric());
                    text.contains(['$', '{', '}']) || words.any(|word| NAMES.contains(&word))
                })
                .collect();
            assert!(raw.is_empty(), "items {has_items}: {raw:#?}");
        }
    }

    #[test]
    fn the_curves_of_this_client_are_sorted_by_name() {
        let names: Vec<_> = CURVES.lines().map(|line| line.split('\t').next()).collect();
        assert!(names.is_sorted_by(|before, after| before < after));
        assert!(CURVES.is_empty() || CURVES.ends_with('\n'));
    }

    /// The search needs sorted rows with three fields. The spell texts keep the variables of the client, and
    /// `the_number_of_the_gaps_does_not_grow` reads them; the texts of the items have none.
    #[test]
    fn the_files_of_this_client_are_sorted_and_have_no_raw_part() {
        for (table, has_variables) in [(SPELLS, true), (LEARN, false)] {
            assert!(table.ends_with('\n'));
            let mut last = 0;
            for line in rows(table) {
                let fields: Vec<_> = line.split('\t').collect();
                let id: u32 = fields[0].parse().expect("ID");
                assert!(fields.len() == 3 && id > last, "{line}");
                let is_marked = |place| fields[2][place + 1..].starts_with(['z', '{', '#']);
                assert!(
                    has_variables
                        || fields[2]
                            .match_indices('$')
                            .all(|(place, _)| is_marked(place)),
                    "{line}"
                );
                last = id;
            }
        }
    }
}
