//! The row of a spell tooltip with the cast time on the left and the full cooldown on the right.
//! VERIFIED on Retail and Mists (clean room answer 314, A and B). INFERRED: PTR and Forever do as
//! Retail, the other clients as Mists. See `docs/specs/tooltip-spell-composition.md`.

use super::super::LINE_TYPE_SPELL_PASSIVE;
use super::builders::push_tooltip_line;
use super::spell::{cast_time_text, highlight_color, push_highlight_pair};
use super::spell_cooldown_lines::total_cooldown_text;
use super::{global_text, val_to_string};
use crate::c_api::global_val;
use crate::c_api::spell_affordability::{applicable_costs, total_cost_points};
use crate::c_api::spell_tooltip::SpellTooltipInput;
use crate::c_api::spell_tooltip_cost::spell_cost_line;
use crate::client_profile::ACTIVE;
use crate::lua_api::SimState;
use crate::lua_api::methods::borrow_state;
use crate::spell_cast_rows::{CastRowRule, CastRowRules, PassiveLine, cast_row_rules};
use crate::spell_cast_times::player_cast_time_ms;
use crate::spells::get_spell;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

/// Return the index of the next row. Without a left text there is no row: the cooldown never moves
/// to the left side.
pub(super) fn push_cast_row(
    state: &mut LuaState,
    lines: Val,
    index: i64,
    spell_id: u32,
    input: &SpellTooltipInput,
    is_link: bool,
) -> LuaResult<i64> {
    if !input.cast_row_is_visible() {
        return Ok(index);
    }
    let rules = cast_row_rules(spell_id);
    if let Some(line) = rules.passive_line() {
        return Ok(push_passive_line(state, lines, index, spell_id, line));
    }
    if rules.has(CastRowRule::NoRow) {
        return Ok(index);
    }
    let cooldown = if rules.has(CastRowRule::NoCooldownText) {
        None
    } else {
        total_cooldown_text(state, spell_id)?
    };
    let left = if rules.has(CastRowRule::NoCastText) {
        hidden_cast_text(cooldown.is_some())
    } else {
        cast_text(state, spell_id, supplied_cast_ms(input, is_link), rules)?
    };
    let Some(left) = left else {
        return Ok(index);
    };
    push_highlight_pair(state, lines, index, &left, cooldown.as_deref());
    Ok(index + 1)
}

/// VERIFIED on Retail, PTR and Forever, absent on Mists (clean room answers 314 and 402).
fn push_passive_line(
    state: &mut LuaState,
    lines: Val,
    index: i64,
    spell_id: u32,
    line: PassiveLine,
) -> i64 {
    let global = match line {
        PassiveLine::Passive => "SPELL_PASSIVE",
        PassiveLine::Upgrade => "SPELL_UPGRADE",
        PassiveLine::Curio => "SPELL_CURIO",
    };
    let Some(text) = global_text(state, global) else {
        return index;
    };
    if line == PassiveLine::Passive {
        let color = Some(highlight_color(state));
        push_tooltip_line(
            state,
            lines,
            index,
            LINE_TYPE_SPELL_PASSIVE,
            &text,
            color,
            false,
        );
    } else {
        // INFERRED: the right text of the name line is the subtext of the spell.
        let subtext = get_spell(spell_id).map_or("", |spell| spell.subtext);
        push_highlight_pair(state, lines, index, &text, Some(subtext));
    }
    index + 1
}

/// Retail keeps the cooldown on the right of a space. UNKNOWN, so without a row here: the row of
/// Retail without a cooldown, and the left text of Mists.
fn hidden_cast_text(has_cooldown: bool) -> Option<String> {
    (has_cooldown && ACTIVE.shares_retail_12_api()).then(|| " ".to_owned())
}

fn supplied_cast_ms(input: &SpellTooltipInput, is_link: bool) -> Option<i32> {
    input.link_cast_ms.filter(|_| is_link).or(input.cast_ms)
}

/// None if the client data does not give the text.
fn cast_text(
    state: &mut LuaState,
    spell_id: u32,
    supplied_ms: Option<i32>,
    rules: CastRowRules,
) -> LuaResult<Option<String>> {
    if supplied_ms.is_none() && rules.has(CastRowRule::NoCastData) {
        return Ok(None);
    }
    let cast_ms = match supplied_ms {
        Some(milliseconds) => milliseconds,
        None => player_cast_time_ms(&*borrow_state(state)?, spell_id),
    };
    if cast_ms > 0 {
        return cast_time_text(state, cast_ms).map(Some);
    }
    let is_negative =
        cast_ms < 0 || (supplied_ms.is_none() && rules.has(CastRowRule::NegativeTime));
    let has_cost = has_cost(&*borrow_state(state)?, spell_id);
    let text = global_val(state, timeless_cast_text(rules, is_negative, has_cost));
    Ok(val_to_string(state, text))
}

/// The global string of a spell without a cast time.
fn timeless_cast_text(rules: CastRowRules, is_negative: bool, has_cost: bool) -> &'static str {
    let has_ranged_text = !ACTIVE.shares_retail_12_api();
    if rules.has(CastRowRule::Channel) {
        "SPELL_CAST_CHANNELED"
    } else if is_negative {
        "SPELL_CAST_TIME_INSTANT"
    } else if rules.has(CastRowRule::NextSwing) {
        "SPELL_ON_NEXT_SWING"
    } else if has_ranged_text && rules.has(CastRowRule::NextRanged) {
        "SPELL_ON_NEXT_RANGED"
    } else if has_cost {
        "SPELL_CAST_TIME_INSTANT"
    } else {
        "SPELL_CAST_TIME_INSTANT_NO_MANA"
    }
}

/// As for the cast time: a supplied text comes before the client table.
fn has_cost(sim: &SimState, spell_id: u32) -> bool {
    if spell_cost_line(sim, spell_id).is_some() {
        return true;
    }
    applicable_costs(sim, spell_id).any(|cost| total_cost_points(sim, cost) > 0)
}
