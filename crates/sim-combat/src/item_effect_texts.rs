#[cfg(feature = "client-retail")]
#[cfg(test)]
pub(crate) use sim_base::item_effect_texts::LEARN;
#[cfg(feature = "client-ptr")]
#[cfg(test)]
pub(crate) use sim_base::item_effect_texts::LEARN;
#[cfg(feature = "client-wowforever")]
#[cfg(test)]
pub(crate) use sim_base::item_effect_texts::LEARN;
#[cfg(feature = "client-mists")]
#[cfg(test)]
pub(crate) use sim_base::item_effect_texts::LEARN;
#[cfg(feature = "client-wrath")]
#[cfg(test)]
pub(crate) use sim_base::item_effect_texts::LEARN;
#[cfg(any(feature = "client-era", feature = "client-anniversary"))]
#[cfg(test)]
pub(crate) use sim_base::item_effect_texts::LEARN;
#[cfg(feature = "client-retail")]
#[cfg(test)]
pub(crate) use sim_base::item_effect_texts::SPELLS;
#[cfg(feature = "client-ptr")]
#[cfg(test)]
pub(crate) use sim_base::item_effect_texts::SPELLS;
#[cfg(feature = "client-wowforever")]
#[cfg(test)]
pub(crate) use sim_base::item_effect_texts::SPELLS;
#[cfg(feature = "client-mists")]
#[cfg(test)]
pub(crate) use sim_base::item_effect_texts::SPELLS;
#[cfg(feature = "client-wrath")]
#[cfg(test)]
pub(crate) use sim_base::item_effect_texts::SPELLS;
#[cfg(any(feature = "client-era", feature = "client-anniversary"))]
#[cfg(test)]
pub(crate) use sim_base::item_effect_texts::SPELLS;
pub(crate) use sim_base::item_effect_texts::aura_description;
pub(crate) use sim_base::item_effect_texts::row;
#[cfg(test)]
use sim_base::item_effect_texts::row_end;
pub use sim_base::item_effect_texts::spell_description;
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
