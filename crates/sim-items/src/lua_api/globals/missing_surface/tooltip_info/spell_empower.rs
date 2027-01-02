//! The cast text of a spell that the player holds to empower. See
//! `docs/specs/tooltip-spell-composition.md`.

use super::format_global_numeric;
use crate::client_profile::ACTIVE;
use crate::lua_api::methods::borrow_state;
use rilua::LuaResult;
use rilua::vm::state::LuaState;
use sim_base::combat_ratings::Rating;

static ROWS: &str = include_str!("../../../../../../../data/blizzard/spell_empower.tsv");

struct EmpowerRow {
    duration_ms: f64,
    is_hasted: bool,
}

/// INFERRED: PTR has the rows of Retail. UNKNOWN: the rows of Forever, whose table could not be read.
fn empower_row(spell_id: u32) -> Option<EmpowerRow> {
    if !ACTIVE.uses_retail_model() {
        return None;
    }
    ROWS.lines()
        .filter(|line| !line.starts_with('#'))
        .find_map(|line| {
            let mut fields = line.split('\t');
            let spell: u32 = fields.next()?.parse().ok()?;
            if spell != spell_id {
                return None;
            }
            Some(EmpowerRow {
                duration_ms: fields.next()?.parse().ok()?,
                is_hasted: fields.next()? == "1",
            })
        })
}

/// VERIFIED (clean room answer 702): the duration of the spell, not the sum of its stages.
pub fn empower_text(state: &mut LuaState, spell_id: u32) -> LuaResult<Option<String>> {
    let Some(row) = empower_row(spell_id) else {
        return Ok(None);
    };
    let haste_pct = borrow_state(state)?.player.rating_percent(Rating::Haste);
    let duration_ms = if row.is_hasted {
        (row.duration_ms / (1.0 + haste_pct / 100.0)).round()
    } else {
        row.duration_ms
    };
    format_global_numeric(state, "SPELL_CAST_PRESS_HOLD_RELEASE", duration_ms / 1000.0).map(Some)
}
