//! The entries of a spell tooltip with the costs on the left and the range on the right. VERIFIED on Retail,
//! Mists and Forever (clean room answer 321). INFERRED: Era and Anniversary do as Forever, Wrath as
//! Mists. See `docs/specs/spell-tooltip-cost.md`.

use super::spell::push_highlight_spell_line;
use super::{format_global_text, format_global_texts, global_text};
use crate::c_api::spell_tooltip_cost::{CostText, spell_cost_line, table_cost_texts};
use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::methods::borrow_state;
use crate::spell_power::{MANA_POWER_TYPE, SpellPowerCost, get_spell_power};
use crate::spell_ranges::{SpellRange, SpellRangeRule, YardRange, spell_range};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

#[derive(Debug, PartialEq)]
pub(crate) struct CostRangeRow {
    pub left: String,
    pub right: Option<String>,
}

pub(super) fn cost_range_rows(state: &mut LuaState, spell_id: u32) -> LuaResult<Vec<CostRangeRow>> {
    let cost = cost_text(state, spell_id)?;
    let ranges = range_texts(state, spell_id)?;
    Ok(arrange_rows(cost, ranges))
}

/// The rows of a button without details: the client does not look for the texts, but it adds the entry (answers 321, G1
/// and 400, d).
pub(super) fn rows_without_texts() -> Vec<CostRangeRow> {
    arrange_rows(None, Vec::new())
}

/// The entry of the costs and the range is always in the data, with empty strings for the texts that the spell does not
/// have. VERIFIED on Retail and Forever, INFERRED on PTR (clean room answer 400). A tooltip shows no row for an
/// entry without a text. The other clients have only the texts of the spell.
const HAS_EMPTY_TEXTS: bool = ACTIVE.shares_retail_12_api();

/// Only the last range is beside the costs. An earlier one has a row above it with an empty left side.
fn arrange_rows(cost: Option<String>, mut ranges: Vec<String>) -> Vec<CostRangeRow> {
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

/// `25 Energy`: the text of the host, else the costs of the client table with a line feed between them.
fn cost_text(state: &mut LuaState, spell_id: u32) -> LuaResult<Option<String>> {
    let costs = {
        let sim = borrow_state(state)?;
        if let Some(supplied) = spell_cost_line(&sim, spell_id) {
            return Ok(Some(supplied.to_owned()));
        }
        table_cost_texts(&sim, spell_id)
    };
    let mut texts = Vec::with_capacity(costs.len());
    for cost in costs {
        texts.push(match cost {
            CostText::Plain(text) => text,
            CostText::Global { name, values } => format_global_texts(state, &name, &values)?,
        });
    }
    Ok((!texts.is_empty()).then(|| texts.join("\n")))
}

/// The ranges of the host, else those of the client table: the hostile one first.
fn range_texts(state: &mut LuaState, spell_id: u32) -> LuaResult<Vec<String>> {
    let input = super::spell::read_spell_tooltip_input(state, spell_id);
    if !input.range_is_visible() {
        return Ok(Vec::new());
    }
    if !input.ranges.is_empty() {
        let shown = input.ranges.into_iter().filter(|text| !text.is_empty());
        return Ok(shown.collect());
    }
    let range = spell_range(spell_id);
    if range.has(SpellRangeRule::Melee) {
        return Ok(global_text(state, "MELEE_RANGE").into_iter().collect());
    }
    client_range_texts(state, &range)
}

fn client_range_texts(state: &mut LuaState, range: &SpellRange) -> LuaResult<Vec<String>> {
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

/// `Uses 100% mana`: the row of a spell that uses all power.
pub(super) fn push_use_all_row(state: &mut LuaState, lines: Val, index: i64, spell_id: u32) -> i64 {
    let costs = get_spell_power(spell_id).unwrap_or_default();
    let has_text = spell_range(spell_id).has(SpellRangeRule::UsesAllPower) && says_all_mana(costs);
    let text = has_text.then(|| global_text(state, "SPELL_USE_ALL_MANA"));
    let Some(text) = text.flatten() else {
        return index;
    };
    push_highlight_spell_line(state, lines, index, &text);
    index + 1
}

/// VERIFIED on Retail, Forever and Mists (clean room answers 321, A5 and 325, E): a mana cost has the
/// text; without any cost only Mists has it. INFERRED: PTR does as Retail. The other powers have their
/// own texts, but no spell of the tables needs them.
fn says_all_mana(costs: &[SpellPowerCost]) -> bool {
    if costs.is_empty() {
        return matches!(ACTIVE, ClientProfile::Mists | ClientProfile::Wrath);
    }
    costs.iter().any(|cost| cost.power_type == MANA_POWER_TYPE)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Tests the rule only: the spells of the tables that use all mana have no cost row.
    #[test]
    fn a_spell_with_a_mana_cost_can_use_all_mana_on_each_client() {
        let is_older = matches!(ACTIVE, ClientProfile::Mists | ClientProfile::Wrath);
        assert_eq!(says_all_mana(&[]), is_older);
        assert!(says_all_mana(get_spell_power(3).unwrap()), "mana");
        assert!(!says_all_mana(get_spell_power(1454).unwrap()), "health");
    }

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
