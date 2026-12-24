//! Legacy spellbook globals backed by `spellbook_data`.
//!
//! Older Blizzard frames call global spellbook functions instead of the
//! namespaced `C_SpellBook` API. These wrappers keep the legacy return shapes
//! while sharing the same data source as the C API.

use crate::lua_api::globals::action_bar_api::spell_cooldown_times;
use crate::lua_api::globals::real::pet_spell_book;
use crate::lua_api::globals::spellbook_data;
use crate::lua_api::methods::{borrow_state, create_string};
use crate::lua_bridge::{FromStack, stack_val, table_set_rust_fn_static};
use crate::spells;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

pub(crate) fn register_legacy_spell_book_globals(state: &mut LuaState) -> LuaResult<()> {
    register_legacy_spell_book_identity_globals(state)?;
    register_legacy_spell_book_state_globals(state)?;
    register_legacy_spell_book_runtime_globals(state)?;
    Ok(())
}

fn register_legacy_spell_book_identity_globals(state: &mut LuaState) -> LuaResult<()> {
    table_set_rust_fn_static(
        state,
        state.global,
        "GetSpellBookItemName",
        get_spell_book_item_name,
    )?;
    table_set_rust_fn_static(
        state,
        state.global,
        "GetSpellBookItemInfo",
        get_spell_book_item_info,
    )?;
    table_set_rust_fn_static(
        state,
        state.global,
        "GetSpellBookItemTexture",
        get_spell_book_item_texture,
    )?;
    Ok(())
}

fn register_legacy_spell_book_state_globals(state: &mut LuaState) -> LuaResult<()> {
    table_set_rust_fn_static(state, state.global, "IsPassiveSpell", is_passive_spell)?;
    table_set_rust_fn_static(state, state.global, "GetSpecsForSpell", get_specs_for_spell)?;
    table_set_rust_fn_static(state, state.global, "IsTalentSpell", is_talent_spell)?;
    #[cfg(feature = "client-mists")]
    table_set_rust_fn_static(
        state,
        state.global,
        "GetSpellAvailableLevel",
        get_spell_available_level,
    )?;
    Ok(())
}

fn register_legacy_spell_book_runtime_globals(state: &mut LuaState) -> LuaResult<()> {
    table_set_rust_fn_static(
        state,
        state.global,
        "GetSpellBookItemCooldown",
        get_spell_book_item_cooldown,
    )?;
    Ok(())
}

fn get_spell_book_item_name(state: &mut LuaState) -> LuaResult<u32> {
    if pet_spell_book::is_pet_book(state, 2) {
        return pet_spell_book::book_items::name(state);
    }
    let slot = i32::from_stack(state, 1)?;
    let Some((_, entry, _)) = spellbook_data::player_slot(state, slot) else {
        state.push(Val::Nil);
        return Ok(1);
    };

    let spell = spells::get_spell(entry.spell_id);
    let name = spell.map(|spell| spell.name).unwrap_or("Unknown");
    let name = create_string(state, name);
    let sub_name = create_string(state, "");
    state.push(name);
    state.push(sub_name);
    state.push(Val::Num(entry.spell_id as f64));
    Ok(3)
}

fn get_spell_book_item_info(state: &mut LuaState) -> LuaResult<u32> {
    if pet_spell_book::is_pet_book(state, 2) {
        return pet_spell_book::book_items::info(state);
    }
    let slot = i32::from_stack(state, 1)?;
    let Some((_, entry, _)) = spellbook_data::player_slot(state, slot) else {
        state.push(Val::Nil);
        return Ok(1);
    };

    // Only the Mists book has future spells; Era and Anniversary are UNKNOWN.
    let kind = if entry.is_future() {
        "FUTURESPELL"
    } else {
        "SPELL"
    };
    let slot_type = create_string(state, kind);
    state.push(slot_type);
    state.push(Val::Num(entry.spell_id as f64));
    Ok(2)
}

/// The level of a `FUTURESPELL` slot; 0 for any other item.
#[cfg(feature = "client-mists")]
fn get_spell_available_level(state: &mut LuaState) -> LuaResult<u32> {
    let slot = i32::from_stack(state, 1)?;
    let level = spellbook_data::player_slot(state, slot)
        .map(|(_, entry, _)| Val::Num(f64::from(entry.available_level)));
    state.push(level.unwrap_or(Val::Nil));
    Ok(1)
}

fn get_spell_book_item_texture(state: &mut LuaState) -> LuaResult<u32> {
    if pet_spell_book::is_pet_book(state, 2) {
        return pet_spell_book::book_items::texture(state);
    }
    let slot = i32::from_stack(state, 1)?;
    let Some((_, entry, _)) = spellbook_data::player_slot(state, slot) else {
        state.push(Val::Nil);
        return Ok(1);
    };
    let icon_id = spells::get_spell(entry.spell_id)
        .map(|spell| spell.icon_file_data_id)
        .unwrap_or(136243);
    state.push(Val::Num(icon_id as f64));
    Ok(1)
}

fn is_passive_spell(state: &mut LuaState) -> LuaResult<u32> {
    if pet_spell_book::is_pet_book(state, 2) {
        return pet_spell_book::book_items::is_passive(state);
    }
    let first_arg = i32::from_stack(state, 1)?;
    let spell_id = legacy_spell_id_from_arg(state, first_arg);
    let is_passive = spell_id
        .and_then(|id| spellbook_entry(state, id))
        .is_some_and(|(_, entry, _)| entry.is_passive);
    state.push(Val::Bool(is_passive));
    Ok(1)
}

/// `IsTalentSpell(slot, bookType)`, `Mists/SpellBookFrame.lua:366`. A pet spell is no talent.
fn is_talent_spell(state: &mut LuaState) -> LuaResult<u32> {
    let is_talent = !pet_spell_book::is_pet_book(state, 2)
        && legacy_spell_id_from_arg(state, i32::from_stack(state, 1)?)
            .is_some_and(super::mists_talents::is_talent_spell);
    state.push(Val::Bool(is_talent));
    Ok(1)
}

fn get_specs_for_spell(state: &mut LuaState) -> LuaResult<u32> {
    if pet_spell_book::is_pet_book(state, 2) {
        return Ok(0);
    }
    let first_arg = i32::from_stack(state, 1)?;
    let spell_id = legacy_spell_id_from_arg(state, first_arg);
    let Some((_, _, skill_line)) = spell_id.and_then(|id| spellbook_entry(state, id)) else {
        return Ok(0);
    };
    if skill_line.spec_id.is_none() && skill_line.off_spec_id.is_none() {
        return Ok(0);
    }
    let spec_name = create_string(state, skill_line.name);
    state.push(spec_name);
    Ok(1)
}

fn get_pet_spell_cooldown(state: &mut LuaState) -> LuaResult<u32> {
    let Some(spell) = pet_spell_book::slot_spell(state, 1)? else {
        state.push(Val::Nil);
        return Ok(1);
    };
    let (start, duration) = {
        let sim = borrow_state(state)?;
        let now = sim.clock_elapsed().as_secs_f64();
        spell_cooldown_times(&sim, spell.spell_id, now)
    };
    for value in [start, duration, 1.0, 1.0] {
        state.push(Val::Num(value));
    }
    Ok(4)
}

fn get_spell_book_item_cooldown(state: &mut LuaState) -> LuaResult<u32> {
    if pet_spell_book::is_pet_book(state, 2) {
        return get_pet_spell_cooldown(state);
    }
    let slot = i32::from_stack(state, 1)?;
    if spellbook_data::player_slot(state, slot).is_none() {
        state.push(Val::Nil);
        return Ok(1);
    }

    state.push(Val::Num(0.0));
    state.push(Val::Num(0.0));
    state.push(Val::Num(1.0));
    state.push(Val::Num(1.0));
    Ok(4)
}

/// With a book type the argument is a slot, else a spell ID.
fn legacy_spell_id_from_arg(state: &LuaState, first_arg: i32) -> Option<u32> {
    if !matches!(stack_val(state, 2), Val::Nil) {
        return spellbook_data::player_slot(state, first_arg).map(|(_, entry, _)| entry.spell_id);
    }
    u32::try_from(first_arg).ok()
}

fn spellbook_entry(state: &LuaState, spell_id: u32) -> Option<spellbook_data::SpellbookSlot> {
    let lines = spellbook_data::catalogue_for_lua(state);
    let (slot, _) = spellbook_data::find_catalogue_slot(lines, spell_id)?;
    spellbook_data::slot_at(lines, slot)
}
