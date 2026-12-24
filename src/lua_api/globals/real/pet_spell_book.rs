//! The pet spellbook: `HasPetSpells` and the book argument `"pet"` of the spellbook globals.
//!
//! The rows are `SimState.pet.spells`, thus they go away with the pet. INFERRED: the book keeps the
//! order of the rows and counts passive spells.

use crate::lua_api::methods::{borrow_state, borrow_state_mut, create_string, val_to_string};
use crate::lua_api::script_helpers::fire_named_event_state;
use crate::lua_api::state::PetSpell;
use crate::lua_bridge::{FromStack, stack_val};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val, runtime_error};

const WARLOCK_CLASS_INDEX: i32 = 9;

/// `HasPetSpells() -> numPetSpells, petNameToken`; nothing without pet spells
/// (`SpellBookDocumentation.lua:53` of Mists, Era and Anniversary, 482 of Retail).
pub(crate) fn has_pet_spells(state: &mut LuaState) -> LuaResult<u32> {
    let (count, class) = {
        let sim = borrow_state(state)?;
        (sim.pet.spells.len(), sim.player.class_index)
    };
    if count == 0 {
        return Ok(0);
    }
    // INFERRED: the strings PET_TYPE_DEMON and PET_TYPE_PET are the only ones.
    let token = if class == WARLOCK_CLASS_INDEX {
        "DEMON"
    } else {
        "PET"
    };
    let token = create_string(state, token);
    state.push(Val::Num(count as f64));
    state.push(token);
    Ok(2)
}

/// `A_Admin.SetPetSpells(json)`: the spellbook rows of the summoned pet.
pub(crate) fn set_pet_spells(state: &mut LuaState) -> LuaResult<u32> {
    let json = String::from_stack(state, 1)?;
    let spells: Vec<PetSpell> = serde_json::from_str(&json)
        .map_err(|error| runtime_error(format!("SetPetSpells: {error}")))?;
    {
        let mut sim = borrow_state_mut(state)?;
        if !sim.pet.is_present() {
            return Err(runtime_error("SetPetSpells: no pet is summoned"));
        }
        sim.pet.spells = spells;
    }
    fire_named_event_state(state, "SPELLS_CHANGED", &[]);
    Ok(0)
}

/// Is the argument at `position` the pet book (`BOOKTYPE_PET`)?
pub(crate) fn is_pet_book(state: &LuaState, position: i32) -> bool {
    let book = stack_val(state, position);
    matches!(book, Val::Str(_))
        && val_to_string(state, book).is_some_and(|book| book.eq_ignore_ascii_case("pet"))
}

/// The pet spell in the one-based book slot at `position`.
pub(crate) fn slot_spell(state: &LuaState, position: i32) -> LuaResult<Option<PetSpell>> {
    let index = match stack_val(state, position) {
        Val::Num(slot) if slot >= 1.0 => slot as usize - 1,
        _ => return Ok(None),
    };
    Ok(borrow_state(state)?.pet.spells.get(index).cloned())
}

/// `CastSpell(slot, "pet")` uses the action of the spell on the pet bar.
#[cfg(not(feature = "client-wrath"))]
pub(crate) fn cast_from_book(state: &mut LuaState) -> LuaResult<u32> {
    let Some(spell) = slot_spell(state, 1)? else {
        return Ok(0);
    };
    match crate::c_api::c_spell::autocast::pet_slot(state, spell.spell_id)? {
        Some(index) => super::pet_bar::use_pet_action(state, index),
        None => Ok(0),
    }
}

/// The spellbook item globals of Mists, Era and Anniversary with the pet book.
#[cfg(classic_client_api)]
pub(crate) mod book_items {
    use super::{LuaResult, LuaState, PetSpell, Val, create_string, slot_spell};

    fn with_spell(
        state: &mut LuaState,
        push: fn(&mut LuaState, &PetSpell) -> u32,
    ) -> LuaResult<u32> {
        match slot_spell(state, 1)? {
            Some(spell) => Ok(push(state, &spell)),
            None => {
                state.push(Val::Nil);
                Ok(1)
            }
        }
    }

    /// `name, subtext, spellID`.
    pub(crate) fn name(state: &mut LuaState) -> LuaResult<u32> {
        with_spell(state, |state, spell| {
            let name = create_string(state, &spell.name);
            let subtext = create_string(state, &spell.subtext);
            state.push(name);
            state.push(subtext);
            state.push(Val::Num(f64::from(spell.spell_id)));
            3
        })
    }

    /// `"PETACTION", actionID`. INFERRED: the action ID of a pet spell is its spell ID.
    pub(crate) fn info(state: &mut LuaState) -> LuaResult<u32> {
        with_spell(state, |state, spell| {
            let kind = create_string(state, "PETACTION");
            state.push(kind);
            state.push(Val::Num(f64::from(spell.spell_id)));
            2
        })
    }

    pub(crate) fn texture(state: &mut LuaState) -> LuaResult<u32> {
        with_spell(state, |state, spell| {
            state.push(Val::Num(f64::from(spell.icon)));
            1
        })
    }

    pub(crate) fn is_passive(state: &mut LuaState) -> LuaResult<u32> {
        let passive = slot_spell(state, 1)?.is_some_and(|spell| spell.passive);
        state.push(Val::Bool(passive));
        Ok(1)
    }
}
