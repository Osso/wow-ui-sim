use super::{format_global_text, format_global_texts, global_text};
use crate::client_profile::ACTIVE;
use crate::spell_ranges::SpellRange;
use crate::spell_ranges::YardRange;
use rilua::LuaResult;
use rilua::vm::state::LuaState;

#[derive(Debug, PartialEq)]
pub struct CostRangeRow {
    pub left: String,
    pub right: Option<String>,
}

/// The rows of a button without details: the client does not look for the texts, but it adds the entry (answers 321, G1
/// and 400, d).
pub fn rows_without_texts() -> Vec<CostRangeRow> {
    arrange_rows(None, Vec::new())
}

/// The entry of the costs and the range is always in the data, with empty strings for the texts that the spell does not
/// have. VERIFIED on Retail and Forever, INFERRED on PTR (clean room answer 400). A tooltip shows no row for an
/// entry without a text. The other clients have only the texts of the spell.
const HAS_EMPTY_TEXTS: bool = ACTIVE.shares_retail_12_api();

/// Only the last range is beside the costs. An earlier one has a row above it with an empty left side.
pub fn arrange_rows(cost: Option<String>, mut ranges: Vec<String>) -> Vec<CostRangeRow> {
    let no_text = || HAS_EMPTY_TEXTS.then(String::new);
    if HAS_EMPTY_TEXTS && cost.is_none() && ranges.is_empty() {
        ranges.push(String::new());
    }
    let Some(cost) = cost else {
        let rows = ranges.into_iter();
        return rows
            .map(|left| CostRangeRow {
                left,
                right: no_text(),
            })
            .collect();
    };
    let cost_row = CostRangeRow {
        left: cost,
        right: ranges.pop().or_else(no_text),
    };
    let rows_above = ranges.into_iter().map(|range| CostRangeRow {
        left: String::new(),
        right: Some(range),
    });
    rows_above.chain([cost_row]).collect()
}

pub fn client_range_texts(state: &mut LuaState, range: &SpellRange) -> LuaResult<Vec<String>> {
    let named = if range.hostile == range.friendly {
        vec![(None, range.hostile)]
    } else {
        vec![
            (Some("ENEMY"), range.hostile),
            (Some("FRIENDLY"), range.friendly),
        ]
    };
    let mut texts = Vec::new();
    for (name, yards) in named {
        texts.extend(yards_text(state, name, yards)?);
    }
    Ok(texts)
}

/// `40 yd range`, `8-25 yd range`, `Enemy: 30 yd range` or `Unlimited range`.
fn yards_text(
    state: &mut LuaState,
    name: Option<&str>,
    range: YardRange,
) -> LuaResult<Option<String>> {
    let YardRange { minimum, maximum } = range;
    if maximum == 0 {
        return Ok(None);
    }
    if range.is_unlimited() {
        return Ok(global_text(state, "SPELL_RANGE_UNLIMITED"));
    }
    let numbers = if minimum == 0 {
        maximum.to_string()
    } else {
        format!("{minimum}-{maximum}")
    };
    match name.and_then(|name| global_text(state, name)) {
        Some(name) => format_global_texts(state, "SPELL_RANGE_DUAL", &[name, numbers]),
        None => format_global_text(state, "SPELL_RANGE", &numbers),
    }
    .map(Some)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The right side of an entry with a text on the left only.
    const NO_TEXT: Option<&str> = if HAS_EMPTY_TEXTS { Some("") } else { None };

    fn rows(cost: Option<&str>, ranges: &[&str]) -> Vec<(String, Option<String>)> {
        let ranges = ranges.iter().map(|&range| range.to_owned()).collect();
        let rows = arrange_rows(cost.map(str::to_owned), ranges);
        rows.into_iter().map(|row| (row.left, row.right)).collect()
    }

    fn row(left: &str, right: Option<&str>) -> (String, Option<String>) {
        (left.to_owned(), right.map(str::to_owned))
    }

    #[test]
    fn the_last_range_is_beside_the_cost() {
        assert_eq!(rows(Some("5 Mana"), &[]), [row("5 Mana", NO_TEXT)]);
        assert_eq!(rows(Some("5 Mana"), &["far"]), [row("5 Mana", Some("far"))]);
        assert_eq!(
            rows(Some("5 Mana"), &["enemy", "friend"]),
            [row("", Some("enemy")), row("5 Mana", Some("friend"))]
        );
    }

    #[test]
    fn a_range_without_a_cost_is_on_the_left() {
        assert_eq!(rows(None, &["near"]), [row("near", NO_TEXT)]);
        assert_eq!(
            rows(None, &["enemy", "friend"]),
            [row("enemy", NO_TEXT), row("friend", NO_TEXT)]
        );
    }

    #[test]
    fn a_spell_without_both_texts_has_an_empty_entry_on_the_modern_clients() {
        let expected: Vec<_> = NO_TEXT.iter().map(|text| row("", Some(*text))).collect();
        assert_eq!(rows(None, &[]), expected);
    }
}
