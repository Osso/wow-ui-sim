//! Forever 70707 SpellDocumentation.lua:11–18,694–707. The gamepad button
//! uses the current repeat to display checked and flashing state. INFERRED:
//! use the starter-spell Auto Repeat bit to admit an ordinary cast to that state.

use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::{borrow_state, borrow_state_mut};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};
#[cfg(feature = "client-wowforever")]
use std::sync::OnceLock;

#[cfg(feature = "client-wowforever")]
const SPELL_MISC: &str = include_str!(
    "../../../data/db2/wowforever-1.60.1.70707/SpellMisc-starter-spellbook-subset.csv"
);
#[cfg(feature = "client-wowforever")]
const AUTO_REPEAT: i32 = 0x20;
#[cfg(feature = "client-wowforever")]
const DIFFICULTY: usize = 18;
#[cfg(feature = "client-wowforever")]
const ATTRIBUTES_2: usize = 3;
#[cfg(feature = "client-wowforever")]
static AUTO_REPEAT_IDS: OnceLock<Vec<u32>> = OnceLock::new();

pub(super) fn is_auto_repeat_spell(state: &mut LuaState) -> LuaResult<u32> {
    let spell = super::read_public_spell_identifier_at(state, 1, "C_Spell.IsAutoRepeatSpell")?;
    let active = borrow_state(state)?.ranged_slot.active_repeat_spell;
    state.push(Val::Bool(active.is_some() && spell == active));
    Ok(1)
}

pub(super) fn cancel_auto_repeat_spell(state: &mut LuaState) -> LuaResult<u32> {
    let cancelled = {
        let mut sim = borrow_state_mut(state)?;
        sim.player.present && sim.ranged_slot.active_repeat_spell.take().is_some()
    };
    if cancelled {
        dispatch_event_now(state, "STOP_AUTOREPEAT_SPELL", &[])?;
    }
    state.push(Val::Bool(cancelled));
    Ok(1)
}

#[cfg(feature = "client-wowforever")]
pub(crate) fn start_auto_repeat_if_capable(state: &mut LuaState, spell_id: u32) -> LuaResult<bool> {
    if !can_repeat(spell_id) {
        return Ok(false);
    }
    let previous = borrow_state_mut(state)?
        .ranged_slot
        .active_repeat_spell
        .replace(spell_id);
    if previous != Some(spell_id) {
        dispatch_event_now(state, "START_AUTOREPEAT_SPELL", &[])?;
    }
    Ok(true)
}

#[cfg(feature = "client-wowforever")]
fn can_repeat(id: u32) -> bool {
    AUTO_REPEAT_IDS
        .get_or_init(|| {
            SPELL_MISC
                .lines()
                .skip(1)
                .filter_map(read_auto_repeat_spell)
                .collect()
        })
        .contains(&id)
}

#[cfg(feature = "client-wowforever")]
fn read_auto_repeat_spell(row: &str) -> Option<u32> {
    let mut fields = row.split(',');
    let attrs = fields.nth(ATTRIBUTES_2)?.parse::<i32>().ok()?;
    let difficulty = fields.nth(DIFFICULTY - ATTRIBUTES_2 - 1)?;
    if difficulty != "0" || attrs & AUTO_REPEAT == 0 {
        return None;
    }
    fields.last()?.parse().ok()
}
