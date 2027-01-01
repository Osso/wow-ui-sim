//! The spell book verbs of Mists, Vanilla and TBC: `PickupSpellBookItem`, `GetSpellLink` and
//! `GetSpellTradeSkillLink` name a spell by its slot in the legacy book or in the pet book.

use super::pet_spell_book::{is_pet_book, slot_spell};
use super::stdlib_arguments::usage_integer;
use crate::c_api::c_spell_book::place_spell_on_cursor;
use crate::c_api::item_spell::spell_link_for_id;
use crate::class_spellbook::{self, BookPart};
use crate::lua_api::globals::combat_verbs::spell_id_for_spellbook_slot;
use crate::lua_api::globals::missing_surface::get_spell_link_global;
use crate::lua_api::globals::spellbook_data;
use crate::lua_api::methods::{borrow_state, create_string};
use crate::lua_bridge::{FromStack, stack_val};
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val};

type Global = (&'static str, fn(&mut LuaState) -> LuaResult<u32>);

const GLOBALS: &[Global] = &[
    ("PickupSpellBookItem", pickup_item),
    ("GetSpellLink", get_link),
    ("GetSpellTradeSkillLink", get_trade_skill_link),
    ("IsSelectedSpellBookItem", is_selected),
    ("GetCurrentLevelSpells", get_current_level_spells),
    ("GetCurrentLevelFeatures", get_current_level_features),
];

pub(super) fn register(lua: &mut rilua::Lua) -> crate::Result<()> {
    for &(name, function) in GLOBALS {
        LuaApiMut::register_function(lua, name, function)?;
    }
    Ok(())
}

/// The stock button is checked while the window that its profession spell opens is open.
fn is_selected(state: &mut LuaState) -> LuaResult<u32> {
    let selected = !is_pet_book(state, 2) && opens_the_open_window(state)?;
    state.push(Val::Bool(selected));
    Ok(1)
}

fn opens_the_open_window(state: &LuaState) -> LuaResult<bool> {
    let slot = u32::from_stack(state, 1)?;
    let spell = spell_id_for_spellbook_slot(state, slot);
    let Some(line) = spell.and_then(spellbook_data::profession_skill_line_for_spell) else {
        return Ok(false);
    };
    Ok(borrow_state(state)?.crafting.active_base_profession_id == Some(line))
}

/// `GetCurrentLevelSpells(level) -> spellID, ...`: the new spells of the class and specialization
/// tabs. The banner of a new level lists them (`Cata/LevelUpDisplay.lua:353,417`).
fn get_current_level_spells(state: &mut LuaState) -> LuaResult<u32> {
    push_new_spells(state, BookPart::Class)
}

/// `GetCurrentLevelFeatures(level) -> spellID, ...`: the new spells of the General tab.
fn get_current_level_features(state: &mut LuaState) -> LuaResult<u32> {
    push_new_spells(state, BookPart::General)
}

/// VERIFIED (clean-room 670, Mists): separate numbers, none without a match, and one usage text for
/// both functions.
fn push_new_spells(state: &mut LuaState, part: BookPart) -> LuaResult<u32> {
    let level = usage_integer(state, "Usage: GetCurrentLevelSpells(level)")?;
    let ids = {
        let sim = borrow_state(state)?;
        class_spellbook::spells_new_at(&class_spellbook::player_filter(&sim), level, part)
    };
    for id in &ids {
        state.push(Val::Num(f64::from(*id)));
    }
    Ok(ids.len() as u32)
}

/// The spell of the arguments `slot, bookType`. A pet command slot holds none.
fn book_spell(state: &LuaState) -> LuaResult<Option<u32>> {
    if is_pet_book(state, 2) {
        return Ok(slot_spell(state, 1)?.map(|spell| spell.spell_id));
    }
    let slot = match stack_val(state, 1) {
        Val::Num(slot) if slot >= 1.0 => slot as u32,
        _ => return Ok(None),
    };
    Ok(spell_id_for_spellbook_slot(state, slot))
}

fn pickup_item(state: &mut LuaState) -> LuaResult<u32> {
    if let Some(spell_id) = book_spell(state)? {
        place_spell_on_cursor(state, spell_id)?;
    }
    Ok(0)
}

/// `GetSpellLink(slot, bookType)` or `GetSpellLink(spellID)`.
fn get_link(state: &mut LuaState) -> LuaResult<u32> {
    if !matches!(stack_val(state, 2), Val::Str(_)) {
        return get_spell_link_global(state);
    }
    let link = match book_spell(state)?.and_then(spell_link_for_id) {
        Some(link) => create_string(state, &link),
        None => Val::Nil,
    };
    state.push(link);
    Ok(1)
}

/// `link, spellID` for a spell with a supplied trade skill link, else two nils.
fn get_trade_skill_link(state: &mut LuaState) -> LuaResult<u32> {
    let spell = book_spell(state)?;
    let supplied = {
        let sim = borrow_state(state)?;
        spell.and_then(|id| Some((sim.spell_trade_skill_links.get(&id)?.clone(), id)))
    };
    let (link, spell) = match supplied {
        Some((link, id)) => (create_string(state, &link), Val::Num(id.into())),
        None => (Val::Nil, Val::Nil),
    };
    state.push(link);
    state.push(spell);
    Ok(2)
}
