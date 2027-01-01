use super::wrath_spell_slots::SpellSlot;
use crate::lua_api::methods::{borrow_state, create_string};
use crate::lua_api::state::SimState;
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaError, LuaResult, RuntimeError, Val};
use sim_base::lua_api::globals::real::wrath_spellbook::BookTab;
use sim_base::lua_api::globals::real::wrath_spellbook::book_tabs;
pub(crate) use sim_base::lua_api::globals::real::wrath_spellbook::icon_path;
pub(super) use sim_base::lua_api::globals::real::wrath_spellbook::macro_icons;
pub(crate) use sim_base::lua_api::globals::real::wrath_spellbook::numeric_argument;
use sim_base::lua_api::globals::real::wrath_spellbook::ordered_known_spells;
use sim_base::lua_api::globals::real::wrath_spellbook::slot_record;

pub(super) fn register_actions(lua: &mut rilua::Lua) -> crate::Result<()> {
    LuaApiMut::register_function(lua, "GetKnownSlotFromHighestRankSlot", get_known_slot)?;
    LuaApiMut::register_function(lua, "UpdateSpells", update_spells)?;
    Ok(())
}

fn get_known_slot(state: &mut LuaState) -> LuaResult<u32> {
    // No fractional rounding is modeled: only authenticated integer slots map.
    let compact_index = numeric_argument(state, 1)
        .filter(|number| number.fract() == 0.0)
        .map(|number| number as usize)
        .and_then(|slot| slot.checked_sub(1));
    let known_slot = {
        let sim = borrow_state(state)?;
        let compact = book_tabs(&sim).into_iter().flat_map(|tab| tab.compact);
        // HashSet membership has unique IDs, so this is the first full match.
        compact_index
            .and_then(|index| compact.into_iter().nth(index))
            .map_or(0, |full_index| full_index + 1)
    };
    state.push(Val::Num(known_slot as f64));
    Ok(1)
}

fn update_spells(state: &mut LuaState) -> LuaResult<u32> {
    // Views are derived, but native notification is unconditional and synchronous.
    crate::lua_api::script_helpers::fire_named_event_state(state, "SPELLS_CHANGED", &[]);
    Ok(0)
}

pub(super) fn get_num_spell_tabs(state: &mut LuaState) -> LuaResult<u32> {
    let count = book_tabs(&*borrow_state(state)?).len();
    state.push(Val::Num(count as f64));
    Ok(1)
}

pub(super) fn get_spell_tab_info(state: &mut LuaState) -> LuaResult<u32> {
    let index = numeric_argument(state, 1).ok_or_else(tab_usage_error)? as i32;
    let tabs = book_tabs(&*borrow_state(state)?);
    let position = usize::try_from(index)
        .ok()
        .and_then(|index| index.checked_sub(1))
        .filter(|&position| position < tabs.len());
    let Some(position) = position else {
        state.push(Val::Nil);
        state.push(Val::Nil);
        for _ in 0..4 {
            state.push(Val::Num(0.0));
        }
        return Ok(6);
    };
    let compact_offset = tabs[..position].iter().map(|tab| tab.compact.len()).sum();
    push_tab_info(state, &tabs[position], compact_offset);
    Ok(6)
}

fn push_tab_info(state: &mut LuaState, tab: &BookTab, compact_offset: usize) {
    let name = create_string(state, tab.name);
    let icon = create_string(state, &format!("Interface\\Icons\\{}", tab.icon));
    state.push(name);
    state.push(icon);
    for count in [tab.offset, tab.count, compact_offset, tab.compact.len()] {
        state.push(Val::Num(count as f64));
    }
}

fn tab_usage_error() -> LuaError {
    LuaError::Runtime(RuntimeError {
        message: "Usage: GetSpellTabInfo(index)".into(),
        level: 1,
        traceback: vec![],
    })
}

/// The record of a one-based slot of the player's book.
pub(super) fn known_slot(sim: &SimState, slot: u32) -> Option<SpellSlot> {
    let index = usize::try_from(slot).ok()?.checked_sub(1)?;
    let id = *ordered_known_spells(sim).get(index)?;
    Some(slot_record(id))
}
