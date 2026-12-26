//! The full cooldown, the charges and the running cooldown in a spell tooltip. VERIFIED on Retail
//! and Mists (clean room answer 314). See `docs/specs/tooltip-spell-composition.md`.

use super::cooldown_text::{time_left_text, total_time_text};
use super::format_global_numeric;
use super::spell::push_highlight_spell_line;
use crate::c_api::charge_state::read_charge_state;
use crate::c_api::spell_tooltip_cooldown::{TotalTime, times_left, total_time};
use crate::client_profile::ACTIVE;
use crate::lua_api::methods::borrow_state;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

pub(super) fn total_cooldown_text(
    state: &mut LuaState,
    spell_id: u32,
) -> LuaResult<Option<String>> {
    let time = total_time(&*borrow_state(state)?, spell_id);
    match time {
        TotalTime::Cooldown(seconds) => total_time_text(state, "SPELL_RECAST_TIME", seconds),
        TotalTime::Recharge(seconds) => {
            total_time_text(state, "SPELL_RECAST_TIME_CHARGES", seconds)
        }
    }
}

/// The rows between the cast row and the description. Return the index of the next row.
pub(super) fn push_cooldown_rows(
    state: &mut LuaState,
    lines: Val,
    index: i64,
    spell_id: u32,
    is_link: bool,
) -> LuaResult<i64> {
    let left = times_left(&*borrow_state(state)?, spell_id, is_link);
    let recharge = left
        .recharge
        .map(|seconds| time_left_text(state, "SPELL_RECHARGE_TIME", seconds))
        .transpose()?;
    let max_charges = if shows_charges_before_description() {
        max_charges_text(state, spell_id)?
    } else {
        None
    };
    let cooldown = left
        .cooldown
        .map(|seconds| time_left_text(state, "ITEM_COOLDOWN_TIME", seconds))
        .transpose()?;
    Ok(push_rows(
        state,
        lines,
        index,
        [recharge, max_charges, cooldown],
    ))
}

/// The row after the description.
pub(super) fn push_last_row(
    state: &mut LuaState,
    lines: Val,
    index: i64,
    spell_id: u32,
) -> LuaResult<()> {
    if !shows_charges_before_description() {
        let max_charges = max_charges_text(state, spell_id)?;
        push_rows(state, lines, index, [max_charges]);
    }
    Ok(())
}

fn push_rows<const N: usize>(
    state: &mut LuaState,
    lines: Val,
    mut index: i64,
    texts: [Option<String>; N],
) -> i64 {
    for text in texts.into_iter().flatten() {
        push_highlight_spell_line(state, lines, index, &text);
        index += 1;
    }
    index
}

/// VERIFIED: Retail yes, Mists no. INFERRED: PTR and Forever as Retail, the others as Mists.
fn shows_charges_before_description() -> bool {
    ACTIVE.shares_retail_12_api()
}

/// The maximum of the charges, from 2.
fn max_charges_text(state: &mut LuaState, spell_id: u32) -> LuaResult<Option<String>> {
    let charges = read_charge_state(&*borrow_state(state)?, Some(spell_id));
    let maximum = charges.map_or(0, |charges| charges.max_charges);
    if maximum < 2 {
        return Ok(None);
    }
    format_global_numeric(state, "SPELL_MAX_CHARGES", f64::from(maximum)).map(Some)
}
