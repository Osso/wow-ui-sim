//! Spellbook globals of Vanilla and TBC: General and the tabs of the class, with the
//! known spells by name and rank.

use super::pet_spell_book::{book_items, is_pet_book};
use crate::c_api::c_spell::resolve_spell_argument;
use crate::class_spellbook;
use crate::lua_api::globals::spellbook_data::{self, PROFESSION_LINES, SkillLineData};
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
    ("IsSelectedSpellBookItem", is_selected),
];

/// The skill spell of Mining opens no window (SpellEffect 33).
const MINING_SKILL_SPELL: u32 = 2575;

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

struct BookTab {
    name: &'static str,
    icon: u32,
    spells: Vec<u32>,
}

/// General, then one tab for each skill line of the class with a known spell, as on Wrath
/// (INFERRED). The lines are those of `C_SpellBook`, except that General also has the known
/// profession spells: this book has no profession tab (INFERRED).
fn book_tabs(sim: &SimState) -> Vec<BookTab> {
    let lines = spellbook_data::player_catalogue(sim);
    let (class_lines, professions) = lines.split_at(lines.len() - PROFESSION_LINES.len());
    let mut tabs = class_lines.iter().map(|line| book_tab(sim, line));
    let Some(mut general) = tabs.next() else {
        return Vec::new();
    };
    let known = professions.iter().flat_map(|line| known_spells(sim, line));
    general.spells.extend(known);
    general
        .spells
        .sort_by_key(|&id| class_spellbook::book_order(id));
    let filled = tabs.filter(|tab| !tab.spells.is_empty());
    std::iter::once(general).chain(filled).collect()
}

fn book_tab(sim: &SimState, line: &SkillLineData) -> BookTab {
    BookTab {
        name: line.name,
        icon: line.icon_id,
        spells: known_spells(sim, line).collect(),
    }
}

fn known_spells(sim: &SimState, line: &SkillLineData) -> impl Iterator<Item = u32> {
    let spells = line.spells.iter().map(|entry| entry.spell_id);
    spells.filter(|id| sim.known_spells.contains(id))
}

/// The slots of the legacy book: the tabs one after the other.
fn book(sim: &SimState) -> Vec<BookSpell> {
    let spells = book_tabs(sim).into_iter().flat_map(|tab| tab.spells);
    spells.map(book_spell).collect()
}

/// The one-based tab of the book that holds the spell.
pub(crate) fn tab_of_known_spell(sim: &SimState, spell_id: u32) -> Option<usize> {
    let tabs = book_tabs(sim);
    let index = tabs.iter().position(|tab| tab.spells.contains(&spell_id))?;
    Some(index + 1)
}

/// The spell in the one-based book slot of argument one.
fn slot_spell(state: &LuaState) -> LuaResult<Option<BookSpell>> {
    let slot = match stack_val(state, 1) {
        Val::Num(slot) if slot >= 1.0 => slot as usize,
        _ => return Ok(None),
    };
    Ok(book(&*borrow_state(state)?).into_iter().nth(slot - 1))
}

/// The stock button is checked while the window that its profession spell opens is open.
fn is_selected(state: &mut LuaState) -> LuaResult<u32> {
    let selected = !is_pet_book(state, 2) && opens_the_open_window(state)?;
    state.push(Val::Bool(selected));
    Ok(1)
}

fn opens_the_open_window(state: &LuaState) -> LuaResult<bool> {
    let spell = slot_spell(state)?.filter(|spell| spell.spell != MINING_SKILL_SPELL);
    let line = spell.and_then(|spell| spellbook_data::profession_skill_line_for_spell(spell.spell));
    let Some(line) = line else {
        return Ok(false);
    };
    Ok(borrow_state(state)?.crafting.active_base_profession_id == Some(line))
}

pub(crate) fn spell_in_slot(state: &LuaState, slot: u32) -> Option<u32> {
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
