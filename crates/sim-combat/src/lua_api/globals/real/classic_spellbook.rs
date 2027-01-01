//! Spellbook globals of Vanilla and TBC: General and the tabs of the class, with the
//! known spells by name and rank.

use super::pet_spell_book::{book_items, is_book_slot, is_pet_book};
use crate::c_api::c_spell::resolve_spell_argument;
use crate::lua_api::methods::{borrow_state, create_string};
use crate::lua_api::state::SimState;
use crate::lua_bridge::stack_val;
use crate::spells;
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val};
use sim_base::lua_api::globals::real::classic_spellbook::BookTab;
use sim_base::lua_api::globals::real::classic_spellbook::book_tabs;

type Global = (&'static str, fn(&mut LuaState) -> LuaResult<u32>);

const GLOBALS: &[Global] = &[
    ("IsSpellHidden", is_hidden),
    ("GetSpellBookItemName", get_item_name),
    ("GetSpellBookItemInfo", get_item_info),
    ("GetSpellBookItemTexture", get_item_texture),
    ("GetSpellTexture", get_texture),
];

pub(super) fn register(lua: &mut rilua::Lua) -> crate::Result<()> {
    for &(name, function) in GLOBALS {
        LuaApiMut::register_function(lua, name, function)?;
    }
    Ok(())
}

struct BookSpell {
    spell: u32,
    name: &'static str,
    rank: &'static str,
    icon: u32,
}

fn book_spell(id: u32) -> BookSpell {
    let spell = spells::get_spell(id);
    BookSpell {
        spell: id,
        name: spell.map_or("", |spell| spell.name),
        rank: spell.map_or("", |spell| spell.subtext),
        icon: spell.map_or(0, |spell| spell.icon_file_data_id),
    }
}

/// The slots of the legacy book: the tabs one after the other.
fn book(sim: &SimState) -> Vec<BookSpell> {
    let spells = book_tabs(sim).into_iter().flat_map(|tab| tab.spells);
    spells.map(book_spell).collect()
}

/// The spell in the one-based book slot of argument one.
fn slot_spell(state: &LuaState) -> LuaResult<Option<BookSpell>> {
    let slot = match stack_val(state, 1) {
        Val::Num(slot) if slot >= 1.0 => slot as usize,
        _ => return Ok(None),
    };
    Ok(book(&*borrow_state(state)?).into_iter().nth(slot - 1))
}

pub fn spell_in_slot(state: &LuaState, slot: u32) -> Option<u32> {
    let sim = borrow_state(state).ok()?;
    let index = usize::try_from(slot).ok()?.checked_sub(1)?;
    book(&sim).get(index).map(|entry| entry.spell)
}

pub(crate) fn get_num_spell_tabs(state: &mut LuaState) -> LuaResult<u32> {
    let count = book_tabs(&*borrow_state(state)?).len();
    state.push(Val::Num(count as f64));
    Ok(1)
}

/// `name, texture, offset, numSpells, isGuild, offSpecID, shouldHide, specID`. An index
/// without a tab gives no name and zero slots, as on Wrath: the stock frame can keep the
/// index of a tab that is gone, and computes pages from the slot count.
pub(crate) fn get_spell_tab_info(state: &mut LuaState) -> LuaResult<u32> {
    let tabs = book_tabs(&*borrow_state(state)?);
    let position = match stack_val(state, 1) {
        Val::Num(tab) if tab >= 1.0 => tab as usize - 1,
        _ => tabs.len(),
    };
    let Some(tab) = tabs.get(position) else {
        push_no_tab(state);
        return Ok(8);
    };
    let offset = tabs[..position].iter().map(|tab| tab.spells.len()).sum();
    push_tab_info(state, tab, offset);
    Ok(8)
}

fn push_no_tab(state: &mut LuaState) {
    state.push(Val::Nil);
    state.push(Val::Nil);
    state.push(Val::Num(0.0));
    state.push(Val::Num(0.0));
    state.push(Val::Bool(false));
    state.push(Val::Num(0.0));
    state.push(Val::Bool(false));
    state.push(Val::Num(0.0));
}

fn push_tab_info(state: &mut LuaState, tab: &BookTab, offset: usize) {
    let name = create_string(state, tab.name);
    state.push(name);
    state.push(Val::Num(f64::from(tab.icon)));
    state.push(Val::Num(offset as f64));
    state.push(Val::Num(tab.spells.len() as f64));
    state.push(Val::Bool(false));
    state.push(Val::Num(0.0));
    state.push(Val::Bool(false));
    state.push(Val::Num(0.0));
}

/// `name, subText, spellID`.
fn get_item_name(state: &mut LuaState) -> LuaResult<u32> {
    if is_pet_book(state, 2) {
        return book_items::name(state);
    }
    let Some(entry) = slot_spell(state)? else {
        state.push(Val::Nil);
        return Ok(1);
    };
    let name = create_string(state, entry.name);
    let rank = create_string(state, entry.rank);
    state.push(name);
    state.push(rank);
    state.push(Val::Num(f64::from(entry.spell)));
    Ok(3)
}

fn get_item_info(state: &mut LuaState) -> LuaResult<u32> {
    if is_pet_book(state, 2) {
        return book_items::info(state);
    }
    let Some(entry) = slot_spell(state)? else {
        state.push(Val::Nil);
        return Ok(1);
    };
    // UNKNOWN: what makes an item `FUTURESPELL` natively.
    let kind = create_string(state, "SPELL");
    state.push(kind);
    state.push(Val::Num(f64::from(entry.spell)));
    Ok(2)
}

fn get_item_texture(state: &mut LuaState) -> LuaResult<u32> {
    if is_pet_book(state, 2) {
        return book_items::texture(state);
    }
    let icon = slot_spell(state)?.map(|entry| entry.icon);
    state.push(icon.map_or(Val::Nil, |icon| Val::Num(f64::from(icon))));
    Ok(1)
}

/// `(slot, bookType)`, `(spellID)` or `(name)`.
fn get_texture(state: &mut LuaState) -> LuaResult<u32> {
    if matches!(stack_val(state, 2), Val::Str(_)) {
        return get_item_texture(state);
    }
    let icon = resolve_spell_argument(state, 1).map(|id| book_spell(id).icon);
    state.push(icon.map_or(Val::Nil, |icon| Val::Num(f64::from(icon))));
    Ok(1)
}

/// `IsSpellHidden(slot | name, bookType)`: nothing for an empty slot. VERIFIED on Mists (answer
/// 656, Q12), UNKNOWN on Era. The flag comes from the attributes of the spell; in the Era tables
/// only 15 spells have it, and none is a spell of this book (VERIFIED), so the result is `false`.
fn is_hidden(state: &mut LuaState) -> LuaResult<u32> {
    let is_present = match stack_val(state, 1) {
        Val::Num(_) if is_pet_book(state, 2) => is_book_slot(state, 1)?,
        Val::Num(_) => slot_spell(state)?.is_some(),
        Val::Str(_) => resolve_spell_argument(state, 1).is_some(),
        _ => return Err(rilua::runtime_error("Invalid spell slot in IsSpellHidden")),
    };
    if !is_present {
        return Ok(0);
    }
    state.push(Val::Bool(false));
    Ok(1)
}
