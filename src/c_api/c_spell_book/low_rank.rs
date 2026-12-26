//! `C_SpellBook.IsSpellBookItemLowRank` of Forever (clean-room answer 272).
//!
//! The answer follows from the player book. Not modeled: the native client tests the ID of an
//! active override, but the list of low ranks has base IDs.

use crate::c_api::helpers::{bad_argument, read_untainted_signed32_argument};
use crate::class_spellbook;
use crate::lua_api::globals::spellbook_data::{self, SkillLineData};
use crate::lua_api::methods::borrow_state;
use crate::lua_api::state::SimState;
use crate::lua_bridge::table_set_rust_fn_static;
use rilua::vm::{gc::arena::GcRef, state::LuaState, table::Table};
use rilua::{LuaResult, Val};

const API: &str = "C_SpellBook.IsSpellBookItemLowRank";
const USAGE: &str = "Usage: local isLowRank = C_SpellBook.IsSpellBookItemLowRank(spellBookItem)";

pub(super) fn register(state: &mut LuaState, table: GcRef<Table>) -> LuaResult<()> {
    table_set_rust_fn_static(state, table, "IsSpellBookItemLowRank", is_low_rank)
}

/// VERIFIED: a slot without an item gives false. A pet spell is low only when the player book
/// has the same ID as a low rank.
fn is_low_rank(state: &mut LuaState) -> LuaResult<u32> {
    let slot = read_untainted_signed32_argument(state, 1, API, USAGE)?;
    let bank = read_bank(state)?;
    let low = {
        let sim = borrow_state(state)?;
        let tabs = spellbook_data::player_catalogue(&sim);
        spell_in_slot(&sim, tabs, slot, bank)
            .is_some_and(|id| tabs.iter().any(|tab| is_low_in_tab(tab, id)))
    };
    state.push(Val::Bool(low));
    Ok(1)
}

fn read_bank(state: &LuaState) -> LuaResult<i32> {
    let bank = read_untainted_signed32_argument(state, 2, API, USAGE)?;
    if matches!(bank, 0 | 1) {
        return Ok(bank);
    }
    let error = format!(
        "Invalid spellBank value {bank}. Must be an Enum.SpellBookSpellBank value. - {USAGE}"
    );
    Err(bad_argument(2, API, &error))
}

fn spell_in_slot(
    sim: &SimState,
    tabs: &'static [SkillLineData],
    slot: i32,
    bank: i32,
) -> Option<u32> {
    if bank == 0 {
        return spellbook_data::slot_at(tabs, slot).map(|(_, entry, _)| entry.spell_id);
    }
    let index = usize::try_from(slot.checked_sub(1)?).ok()?;
    sim.pet.spells.get(index).map(|spell| spell.spell_id)
}

/// VERIFIED: the first item with the highest level is kept. Another item with the same name is
/// low when its level is lower, or when the levels are equal and its ID is lower.
fn is_low_in_tab(tab: &SkillLineData, spell_id: u32) -> bool {
    let ids = || tab.spells.iter().map(|entry| entry.spell_id);
    let Some(name) = spell_name(spell_id).filter(|_| ids().any(|id| id == spell_id)) else {
        return false;
    };
    ids()
        .filter(|&id| spell_name(id) == Some(name))
        .reduce(|kept, id| {
            if spell_level(id) > spell_level(kept) {
                id
            } else {
                kept
            }
        })
        .is_some_and(|kept| (spell_level(spell_id), spell_id) < (spell_level(kept), kept))
}

fn spell_name(spell_id: u32) -> Option<&'static str> {
    spellbook_data::spell_metadata(spell_id).map(|(name, _, _)| name)
}

/// `SpellLevels.SpellLevel`; 0 for a spell without a record.
fn spell_level(spell_id: u32) -> i32 {
    class_spellbook::spell(spell_id).map_or(0, |spell| spell.level)
}
