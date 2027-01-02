//! The pet spellbook: `HasPetSpells` and the book argument `"pet"` of the spellbook globals.
//!
//! The rows are `SimState.pet.spells`, thus they go away with the pet. VERIFIED on Mists (clean-room
//! answer 162), UNKNOWN on Era: the book keeps the order of the rows and counts passive spells. On
//! Mists the commands and modes of the pet follow.

use sim_base::lua_api::globals::real::pet_spell_book::book_commands;
#[cfg(any(feature = "client-era", feature = "client-anniversary"))]
use sim_base::lua_api::globals::real::pet_spell_book::book_index;
#[cfg(not(feature = "client-wrath"))]
use sim_base::lua_api::globals::real::pet_spell_book::slot_command;
pub(crate) use sim_base::lua_api::globals::real::pet_spell_book::slot_spell;
pub mod actions;

use crate::client_profile::{ACTIVE, ClientProfile};
#[cfg(not(feature = "client-wrath"))]
use crate::lua_api::globals::combat_verbs::pet_cast::execute_pet_spell;
use crate::lua_api::methods::{borrow_state, borrow_state_mut, create_string, val_to_string};
use crate::lua_api::script_helpers::fire_named_event_state;
use crate::lua_api::state::{PetSpell, SimState};
use crate::lua_bridge::{FromStack, stack_val};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val, runtime_error};
use sim_base::lua_api::globals::spellbook_data::has_no_book_row;

const WARLOCK_CLASS_INDEX: i32 = 9;

fn book_size(sim: &SimState) -> usize {
    sim.pet.spells.len() + book_commands(sim).len()
}

/// `PetHasSpellbook()` of Mists, Era and Anniversary. INFERRED: true when the pet book has an entry,
/// also without an action on the pet bar. Retail shares the handler of `PetHasActionBar`.
pub(crate) fn pet_has_spellbook(state: &mut LuaState) -> LuaResult<u32> {
    let has_book = book_size(&*borrow_state(state)?) > 0;
    state.push(Val::Bool(has_book));
    Ok(1)
}

/// `HasPetSpells() -> numPetSpells, petNameToken`. Without entries: two nils on Mists (VERIFIED),
/// nothing on the other clients (`SpellBookDocumentation.lua:482` of Retail).
pub(crate) fn has_pet_spells(state: &mut LuaState) -> LuaResult<u32> {
    let (count, class) = {
        let sim = borrow_state(state)?;
        (book_size(&sim), sim.player.class_index)
    };
    if count == 0 && ACTIVE == ClientProfile::Mists {
        state.push(Val::Nil);
        state.push(Val::Nil);
        return Ok(2);
    }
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

/// `A_Admin.SetPetSpells(json)`: the spellbook rows of the summoned pet. The client keeps its hidden
/// spells out of the pet list (VERIFIED on Retail, Forever and Mists, clean room answer 279).
pub fn set_pet_spells(state: &mut LuaState) -> LuaResult<u32> {
    let json = String::from_stack(state, 1)?;
    let mut spells: Vec<PetSpell> = serde_json::from_str(&json)
        .map_err(|error| runtime_error(format!("SetPetSpells: {error}")))?;
    spells.retain(|spell| !has_no_book_row(spell.spell_id));
    {
        let mut sim = borrow_state_mut(state)?;
        if !sim.pet.is_present() {
            return Err(runtime_error("SetPetSpells: no pet is summoned"));
        }
        sim.pet.spells = spells;
        sim.usability_watch.mark_dirty();
    }
    fire_named_event_state(state, "SPELLS_CHANGED", &[]);
    Ok(0)
}

/// Is the argument at `position` the pet book (`BOOKTYPE_PET`)?
pub fn is_pet_book(state: &LuaState, position: i32) -> bool {
    let book = stack_val(state, position);
    matches!(book, Val::Str(_))
        && val_to_string(state, book).is_some_and(|book| book.eq_ignore_ascii_case("pet"))
}

/// `C_PetInfo.IsPetActionPassive(petActionID)`: the argument is a packed pet action
/// (`ActionButtonUtil.lua:319`). The pet book and the pet bar hold the rows.
pub fn is_passive_action(sim: &SimState, action: u32) -> bool {
    let is_passive_ability = sim.pet.spells.iter().any(|spell| {
        spell.passive && actions::is_same_action(actions::ability_action(spell.spell_id), action)
    });
    is_passive_ability
        || sim
            .pet_actions
            .iter()
            .any(|slot| slot.passive && actions::holds_action(slot, action))
}

#[cfg(any(feature = "client-era", feature = "client-anniversary"))]
/// Whether the one-based slot argument holds a command or a spell of the pet book.
pub(crate) fn is_book_slot(state: &LuaState, position: i32) -> LuaResult<bool> {
    let size = book_size(&*borrow_state(state)?);
    Ok(book_index(state, position).is_some_and(|index| index < size))
}

/// The spell of a one-based slot of the pet book. The commands and modes after the abilities have none.
#[cfg(modern_retail_api)]
pub(crate) fn book_spell(sim: &SimState, slot: u32) -> Option<u32> {
    let index = usize::try_from(slot).ok()?.checked_sub(1)?;
    sim.pet.spells.get(index).map(|spell| spell.spell_id)
}

/// `CastSpell(slot, "pet")` uses the action of the book entry on the pet bar. A spell without a slot
/// there is cast by the pet (`SpellBookFrame.lua`: Mists 243, Cata 213, Vanilla 191).
#[cfg(not(feature = "client-wrath"))]
pub(crate) fn cast_from_book(state: &mut LuaState) -> LuaResult<u32> {
    let spell = slot_spell(state, 1)?;
    let action = match &spell {
        Some(spell) => Some(actions::ability_action(spell.spell_id)),
        None => slot_command(state, 1)?.map(|command| command.action),
    };
    let Some(action) = action else {
        return Ok(0);
    };
    let index = borrow_state(state)?
        .pet_actions
        .iter()
        .position(|slot| slot.has_action && actions::holds_action(slot, action));
    if let Some(index) = index {
        return super::pet_bar::use_pet_action(state, index);
    }
    if let Some(spell) = spell.filter(|spell| !spell.passive) {
        execute_pet_spell(state, spell.spell_id)?;
    }
    Ok(0)
}

/// The spellbook item globals of Mists, Era and Anniversary with the pet book.
#[cfg(classic_client_api)]
pub mod book_items {
    #[cfg(any(
        any(feature = "client-era", feature = "client-anniversary"),
        feature = "client-mists"
    ))]
    pub(crate) use sim_base::lua_api::globals::real::pet_spell_book::book_items::info;
    #[cfg(any(
        any(feature = "client-era", feature = "client-anniversary"),
        feature = "client-mists"
    ))]
    pub(crate) use sim_base::lua_api::globals::real::pet_spell_book::book_items::name;
    #[cfg(any(
        any(feature = "client-era", feature = "client-anniversary"),
        feature = "client-mists"
    ))]
    pub(crate) use sim_base::lua_api::globals::real::pet_spell_book::book_items::texture;
}
