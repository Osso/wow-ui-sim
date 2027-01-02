//! The entries of a spell tooltip with the costs on the left and the range on the right. VERIFIED on Retail,
//! Mists and Forever (clean room answer 321). INFERRED: Era and Anniversary do as Forever, Wrath as
//! Mists. See `docs/specs/spell-tooltip-cost.md`.

use super::format_global_texts;
use super::global_text;
use super::spell::push_highlight_spell_line;
use crate::c_api::spell_tooltip_cost::{CostText, spell_cost_line, table_cost_texts};
use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::methods::borrow_state;
use crate::spell_power::{MANA_POWER_TYPE, SpellPowerCost, get_spell_power};
use crate::spell_ranges::SpellRangeRule;
use crate::spell_ranges::{player_range, spell_range};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};
pub(crate) use sim_items::lua_api::globals::missing_surface::tooltip_info::spell_cost_range::CostRangeRow;
use sim_items::lua_api::globals::missing_surface::tooltip_info::spell_cost_range::arrange_rows;
use sim_items::lua_api::globals::missing_surface::tooltip_info::spell_cost_range::client_range_texts;
pub(super) use sim_items::lua_api::globals::missing_surface::tooltip_info::spell_cost_range::rows_without_texts;

pub(super) fn cost_range_rows(state: &mut LuaState, spell_id: u32) -> LuaResult<Vec<CostRangeRow>> {
    let cost = cost_text(state, spell_id)?;
    let ranges = range_texts(state, spell_id)?;
    Ok(arrange_rows(cost, ranges))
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
    let range = player_range(&*borrow_state(state)?, spell_id);
    if range.has(SpellRangeRule::HidesRange) {
        return Ok(Vec::new());
    }
    if range.has(SpellRangeRule::Melee) {
        return Ok(global_text(state, "MELEE_RANGE").into_iter().collect());
    }
    client_range_texts(state, &range)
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
}
