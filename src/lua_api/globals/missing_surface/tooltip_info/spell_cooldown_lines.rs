//! The cooldown texts of a spell tooltip and their conditions. The order of the rows is in
//! `spell.rs::push_spell_detail_lines`. See `docs/specs/tooltip-spell-composition.md`.

use super::cooldown_text::{time_left_text, total_time_text};
use crate::c_api::spell_tooltip::SpellTooltipInput;
use crate::c_api::spell_tooltip_cooldown::{SpellTime, time_left, total_time};
use crate::lua_api::methods::borrow_state;
use rilua::LuaResult;
use rilua::vm::state::LuaState;

pub(super) struct SpellCooldownTexts {
    /// The full cooldown, in the row of the cast time.
    pub total: Option<String>,
    /// The time until the next charge or until the cooldown ends.
    pub time_left: Option<String>,
}

/// VERIFIED on Mists (clean room answer 106, item 3): a passive spell has no cast row. INFERRED:
/// each spell that hides its cast time hides the full cooldown too.
pub(super) fn spell_cooldown_texts(
    state: &mut LuaState,
    spell_id: u32,
    input: &SpellTooltipInput,
) -> LuaResult<SpellCooldownTexts> {
    let (total, left) = {
        let sim = borrow_state(state)?;
        (total_time(&sim, spell_id), time_left(&sim, spell_id))
    };
    let total = if input.cast_is_visible() {
        total_text(state, total)?
    } else {
        None
    };
    let time_left = left.map(|left| left_text(state, left)).transpose()?;
    Ok(SpellCooldownTexts { total, time_left })
}

fn total_text(state: &mut LuaState, time: SpellTime) -> LuaResult<Option<String>> {
    match time {
        SpellTime::Cooldown(seconds) => total_time_text(state, "SPELL_RECAST_TIME", seconds),
        SpellTime::Recharge(seconds) => {
            total_time_text(state, "SPELL_RECAST_TIME_CHARGES", seconds)
        }
    }
}

fn left_text(state: &mut LuaState, time: SpellTime) -> LuaResult<String> {
    match time {
        SpellTime::Cooldown(seconds) => time_left_text(state, "ITEM_COOLDOWN_TIME", seconds),
        SpellTime::Recharge(seconds) => time_left_text(state, "SPELL_RECHARGE_TIME", seconds),
    }
}
