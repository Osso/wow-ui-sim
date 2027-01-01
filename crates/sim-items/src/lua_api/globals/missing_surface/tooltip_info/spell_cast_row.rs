//! The row of a spell tooltip with the cast time on the left and the full cooldown on the right.
//! VERIFIED on Retail and Mists (clean room answer 314, A and B). INFERRED: PTR and Forever do as
//! Retail, the other clients as Mists. See `docs/specs/tooltip-spell-composition.md`.

use super::super::LINE_TYPE_SPELL_PASSIVE;
use super::builders::push_tooltip_line;
use super::global_text;
use super::spell::highlight_color;
use super::spell::push_highlight_pair;
use crate::c_api::spell_tooltip::SpellTooltipInput;
use crate::client_profile::ACTIVE;
use crate::spell_cast_rows::PassiveLine;
use crate::spells::get_spell;
use rilua::Val;
use rilua::vm::state::LuaState;

/// VERIFIED on Retail, PTR and Forever, absent on Mists (clean room answers 314 and 402).
pub fn push_passive_line(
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
pub fn hidden_cast_text(has_cooldown: bool) -> Option<String> {
    (has_cooldown && ACTIVE.shares_retail_12_api()).then(|| " ".to_owned())
}

pub fn supplied_cast_ms(input: &SpellTooltipInput, is_link: bool) -> Option<i32> {
    input.link_cast_ms.filter(|_| is_link).or(input.cast_ms)
}
