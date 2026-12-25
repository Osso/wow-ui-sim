//! INFERRED spell-identifier access to the existing pet bar and spellbook autocast models.

use super::{numeric_spell_id, read_public_spell_identifier_at};
use crate::c_api::c_spell_book::{read_auto_cast_flags, update_auto_cast_enabled};
use crate::lua_api::globals::spellbook_data;
use crate::lua_api::methods::{borrow_state, borrow_state_mut, val_to_string};
use crate::lua_api::script_helpers::fire_named_event_state;
use crate::lua_bridge::{FromStack, stack_val, table_set_rust_fn_static};
use rilua::vm::{gc::arena::GcRef, state::LuaState, table::Table};
use rilua::{LuaResult, Val};

pub(super) fn register(state: &mut LuaState, ns: GcRef<Table>) -> LuaResult<()> {
    // Retail SpellDocumentation.lua:198,949,1012; Forever:239,1023,1086.
    table_set_rust_fn_static(state, ns, "GetSpellAutoCast", get_autocast)?;
    table_set_rust_fn_static(state, ns, "SetSpellAutoCastEnabled", set_autocast)?;
    table_set_rust_fn_static(state, ns, "ToggleSpellAutoCast", toggle_autocast)
}

fn resolve_spell(state: &LuaState, api: &str) -> LuaResult<Option<u32>> {
    if let Some(id) = read_public_spell_identifier_at(state, 1, api)? {
        return Ok(Some(id));
    }
    let name = val_to_string(state, stack_val(state, 1)).unwrap_or_default();
    let sim = borrow_state(state)?;
    let pet_id = sim.pet_actions.iter().find_map(|pet| {
        let named = pet
            .name
            .as_ref()
            .is_some_and(|n| n.eq_ignore_ascii_case(&name));
        (pet.has_action && named).then_some(pet.spell_id).flatten()
    });
    drop(sim);
    Ok(pet_id.or_else(|| numeric_spell_id(state, 1)))
}

pub(crate) fn pet_slot(state: &LuaState, id: u32) -> LuaResult<Option<usize>> {
    let sim = borrow_state(state)?;
    Ok(sim
        .pet_actions
        .iter()
        .position(|pet| pet.has_action && pet.spell_id == Some(id)))
}

fn autocast_flags(state: &LuaState, id: u32) -> LuaResult<Option<(bool, bool)>> {
    if let Some(index) = pet_slot(state, id)? {
        let sim = borrow_state(state)?;
        let pet = &sim.pet_actions[index];
        return Ok(Some((
            pet.auto_cast_allowed,
            pet.auto_cast_enabled && pet.auto_cast_allowed,
        )));
    }
    if let Some((slot, bank)) =
        spellbook_data::find_catalogue_slot(spellbook_data::catalogue_for_lua(state), id)
    {
        return Ok(read_auto_cast_flags(state, slot as u32, bank)?
            .map(|flags| (flags.auto_cast_allowed, flags.auto_cast_enabled)));
    }
    Ok(crate::spell_lookup::get_spell(id).map(|_| (false, false)))
}

fn get_autocast(state: &mut LuaState) -> LuaResult<u32> {
    let Some(id) = resolve_spell(state, "C_Spell.GetSpellAutoCast")? else {
        return Ok(0);
    };
    let Some((allowed, enabled)) = autocast_flags(state, id)? else {
        return Ok(0);
    };
    state.push(Val::Bool(allowed));
    state.push(Val::Bool(enabled));
    Ok(2)
}

fn set_autocast(state: &mut LuaState) -> LuaResult<u32> {
    let id = resolve_spell(state, "C_Spell.SetSpellAutoCastEnabled")?;
    let enabled = bool::from_stack(state, 2)?;
    if let Some(id) = id {
        update_autocast(state, id, enabled)?;
    }
    Ok(0)
}

fn toggle_autocast(state: &mut LuaState) -> LuaResult<u32> {
    let Some(id) = resolve_spell(state, "C_Spell.ToggleSpellAutoCast")? else {
        return Ok(0);
    };
    if let Some((true, enabled)) = autocast_flags(state, id)? {
        update_autocast(state, id, !enabled)?;
    }
    Ok(0)
}

fn update_autocast(state: &mut LuaState, id: u32, enabled: bool) -> LuaResult<()> {
    if let Some(index) = pet_slot(state, id)? {
        update_pet_autocast(state, index, enabled)?;
    } else if let Some((slot, bank)) =
        spellbook_data::find_catalogue_slot(spellbook_data::catalogue_for_lua(state), id)
    {
        update_auto_cast_enabled(state, slot as u32, bank, enabled)?;
    }
    Ok(())
}

/// VERIFIED on Mists (clean room answer 113), INFERRED elsewhere: each accepted call signals one
/// `PET_BAR_UPDATE`, also without a change.
pub(crate) fn update_pet_autocast(
    state: &mut LuaState,
    index: usize,
    enabled: bool,
) -> LuaResult<()> {
    {
        let mut sim = borrow_state_mut(state)?;
        let pet = &mut sim.pet_actions[index];
        if !pet.auto_cast_allowed {
            return Ok(());
        }
        pet.auto_cast_enabled = enabled;
    }
    fire_named_event_state(state, "PET_BAR_UPDATE", &[]);
    Ok(())
}
