//! Spellbook globals of Vanilla and TBC: one class tab that lists the known
//! spells by name and rank.

use super::pet_spell_book::{book_items, is_pet_book};
use crate::c_api::c_spell::numeric_spell_id;
use crate::lua_api::game_data::CLASS_LABELS;
use crate::lua_api::globals::spellbook_data;
use crate::lua_api::methods::{borrow_state, create_string};
use crate::lua_api::state::SimState;
use crate::lua_bridge::stack_val;
use crate::spells;
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val};

type Global = (&'static str, fn(&mut LuaState) -> LuaResult<u32>);

const GLOBALS: &[Global] = &[
    ("IsSpellHidden", is_hidden),
    ("GetSpellBookItemName", get_item_name),
    ("GetSpellBookItemInfo", get_item_info),
    ("GetSpellBookItemTexture", get_item_texture),
    ("GetSpellTexture", get_texture),
    ("IsPassiveSpell", is_passive),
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
        icon: spell.map_or(136243, |spell| spell.icon_file_data_id),
    }
}

/// The known spells in the order of `C_SpellBook`, so that both use the same slots.
fn book(sim: &SimState) -> Vec<BookSpell> {
    let lines = spellbook_data::player_catalogue(sim);
    let spells = lines.iter().flat_map(|line| line.spells);
    let known = spells.filter(|entry| sim.known_spells.contains(&entry.spell_id));
    known.map(|entry| book_spell(entry.spell_id)).collect()
}

/// The spell in the one-based book slot of argument one.
fn slot_spell(state: &LuaState) -> LuaResult<Option<BookSpell>> {
    let slot = match stack_val(state, 1) {
        Val::Num(slot) if slot >= 1.0 => slot as usize,
        _ => return Ok(None),
    };
    Ok(book(&*borrow_state(state)?).into_iter().nth(slot - 1))
}

pub(crate) fn spell_in_slot(state: &LuaState, slot: u32) -> Option<u32> {
    let sim = borrow_state(state).ok()?;
    let index = usize::try_from(slot).ok()?.checked_sub(1)?;
    book(&sim).get(index).map(|entry| entry.spell)
}

/// `name, texture, offset, numSpells, isGuild, offSpecID, shouldHide, specID`.
pub(crate) fn get_spell_tab_info(state: &mut LuaState) -> LuaResult<u32> {
    if !matches!(stack_val(state, 1), Val::Num(tab) if tab == 1.0) {
        state.push(Val::Nil);
        return Ok(1);
    }
    let (class, count) = {
        let sim = borrow_state(state)?;
        let index = sim.player.class_index.clamp(1, CLASS_LABELS.len() as i32);
        (CLASS_LABELS[index as usize - 1], book(&sim).len())
    };
    let name = create_string(state, class);
    let icon = create_string(state, "Interface\\Icons\\Spell_Holy_PowerWordShield");
    state.push(name);
    state.push(icon);
    state.push(Val::Num(0.0));
    state.push(Val::Num(count as f64));
    state.push(Val::Bool(false));
    state.push(Val::Num(0.0));
    state.push(Val::Bool(false));
    state.push(Val::Num(0.0));
    Ok(8)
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
    let icon = numeric_spell_id(state, 1).map(|id| book_spell(id).icon);
    state.push(icon.map_or(Val::Nil, |icon| Val::Num(f64::from(icon))));
    Ok(1)
}

/// No modeled spell is hidden from the book.
fn is_hidden(state: &mut LuaState) -> LuaResult<u32> {
    state.push(Val::Bool(false));
    Ok(1)
}

/// The class trainer data names no passive spell; the rows of the pet book do.
fn is_passive(state: &mut LuaState) -> LuaResult<u32> {
    if is_pet_book(state, 2) {
        return book_items::is_passive(state);
    }
    state.push(Val::Bool(false));
    Ok(1)
}
