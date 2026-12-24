//! The legacy spell autocast globals. They read and change the pet action slots, as
//! `TogglePetAutocast` does.
//!
//! Vendor callers: Wrath `ChatFrame.lua:1380-1398` and `SpellBookFrame.lua:348,473`; Mists, Era and
//! Anniversary `Blizzard_ChatFrameBase/Classic/SlashCommandsOverrides.lua:23-42`.

use crate::c_api::c_spell::autocast::{pet_slot, update_pet_autocast};
use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::globals::real::pet_spell_book::{is_pet_book, slot_spell};
use crate::lua_api::globals::spellbook_data::split_spell_subtext;
use crate::lua_api::methods::{borrow_state, val_to_string};
use crate::lua_api::state::PetActionSlot;
use crate::lua_bridge::stack_val;
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val};

pub(crate) fn register_all(lua: &mut rilua::Lua) -> crate::Result<()> {
    LuaApiMut::register_function(lua, "GetSpellAutocast", get_spell_autocast)?;
    if ACTIVE.is_classic() {
        LuaApiMut::register_function(lua, "EnableSpellAutocast", enable_spell_autocast)?;
        LuaApiMut::register_function(lua, "DisableSpellAutocast", disable_spell_autocast)?;
        LuaApiMut::register_function(lua, "ToggleSpellAutocast", toggle_spell_autocast)?;
    }
    Ok(())
}

/// `GetSpellAutocast(spell)` returns `(isAutoCastable, isAutoCasting)`.
fn get_spell_autocast(state: &mut LuaState) -> LuaResult<u32> {
    let (allowed, enabled) = match pet_action_argument(state)? {
        Some(index) => {
            let sim = borrow_state(state)?;
            let slot = &sim.pet_actions[index];
            (
                slot.auto_cast_allowed,
                slot.auto_cast_allowed && slot.auto_cast_enabled,
            )
        }
        None => (false, false),
    };
    state.push(Val::Bool(allowed));
    state.push(Val::Bool(enabled));
    Ok(2)
}

fn enable_spell_autocast(state: &mut LuaState) -> LuaResult<u32> {
    change_autocast(state, |_| true)
}

fn disable_spell_autocast(state: &mut LuaState) -> LuaResult<u32> {
    change_autocast(state, |_| false)
}

fn toggle_spell_autocast(state: &mut LuaState) -> LuaResult<u32> {
    change_autocast(state, |enabled| !enabled)
}

fn change_autocast(state: &mut LuaState, next: fn(bool) -> bool) -> LuaResult<u32> {
    let Some(index) = pet_action_argument(state)? else {
        return Ok(0);
    };
    let enabled = borrow_state(state)?.pet_actions[index].auto_cast_enabled;
    update_pet_autocast(state, index, next(enabled))?;
    Ok(0)
}

/// The pet action of `(name [, rank])`, `(spellID)` or `(slot, bookType)`.
fn pet_action_argument(state: &mut LuaState) -> LuaResult<Option<usize>> {
    let value = stack_val(state, 1);
    match value {
        Val::Str(_) => {
            let text = val_to_string(state, value).unwrap_or_default();
            let rank = match stack_val(state, 2) {
                rank @ Val::Str(_) => val_to_string(state, rank),
                _ => None,
            };
            let sim = borrow_state(state)?;
            Ok(find_named_action(&sim.pet_actions, &text, rank.as_deref()))
        }
        Val::Num(_) if matches!(stack_val(state, 2), Val::Str(_)) => book_slot_action(state),
        Val::Num(id) => pet_slot(state, id as u32),
        _ => Ok(None),
    }
}

/// Wrath has its own slot records for both books.
fn book_slot_action(state: &mut LuaState) -> LuaResult<Option<usize>> {
    use super::wrath_spell_slots::find_numeric_spell_slot;

    if ACTIVE != ClientProfile::Wrath {
        if !is_pet_book(state, 2) {
            return Ok(None);
        }
        return match slot_spell(state, 1)? {
            Some(spell) => pet_slot(state, spell.spell_id),
            None => Ok(None),
        };
    }
    match find_numeric_spell_slot(state, 1, "GetSpellAutocast")? {
        Some(record) => pet_slot(state, record.spell_id),
        None => Ok(None),
    }
}

/// `Name` with an optional separate rank, or `Name(rank)`.
fn find_named_action(
    actions: &[PetActionSlot],
    text: &str,
    separate_rank: Option<&str>,
) -> Option<usize> {
    let find = |name: &str, rank: Option<&str>| {
        actions.iter().position(|slot| {
            let named = slot
                .name
                .as_deref()
                .is_some_and(|own| own.eq_ignore_ascii_case(name));
            slot.has_action
                && !slot.is_token
                && named
                && rank.is_none_or(|rank| has_rank(slot, rank))
        })
    };
    find(text, separate_rank).or_else(|| {
        let (name, rank) = split_spell_subtext(text)?;
        find(name.trim_end(), Some(rank))
    })
}

fn has_rank(slot: &PetActionSlot, rank: &str) -> bool {
    slot.spell_id
        .and_then(crate::spells::get_spell)
        .is_some_and(|spell| spell.subtext.eq_ignore_ascii_case(rank))
}
