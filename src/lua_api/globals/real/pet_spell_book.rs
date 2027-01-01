//! The pet spellbook: `HasPetSpells` and the book argument `"pet"` of the spellbook globals.
//!
//! The rows are `SimState.pet.spells`, thus they go away with the pet. VERIFIED on Mists (clean-room
//! answer 162), UNKNOWN on Era: the book keeps the order of the rows and counts passive spells. On
//! Mists the commands and modes of the pet follow.

pub(crate) mod actions;

use crate::client_profile::{ACTIVE, ClientProfile};
#[cfg(not(feature = "client-wrath"))]
use crate::lua_api::globals::combat_verbs::pet_cast::execute_pet_spell;
use crate::lua_api::methods::{borrow_state, borrow_state_mut, create_string, val_to_string};
use crate::lua_api::script_helpers::fire_named_event_state;
use crate::lua_api::state::{PetSpell, SimState};
use crate::lua_bridge::{FromStack, stack_val};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val, runtime_error};

const WARLOCK_CLASS_INDEX: i32 = 9;

/// VERIFIED on Mists: the pet book has the commands. INFERRED: only with a summoned pet.
fn book_commands(sim: &SimState) -> &'static [actions::PetCommand] {
    if ACTIVE == ClientProfile::Mists && sim.pet.is_present() {
        &actions::BOOK_COMMANDS
    } else {
        &[]
    }
}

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
        sim.usability_watch.mark_dirty();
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

/// `C_PetInfo.IsPetActionPassive(petActionID)`: the argument is a packed pet action
/// (`ActionButtonUtil.lua:319`). The pet book and the pet bar hold the rows.
pub(crate) fn is_passive_action(sim: &SimState, action: u32) -> bool {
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

fn book_index(state: &LuaState, position: i32) -> Option<usize> {
    match stack_val(state, position) {
        Val::Num(slot) if slot >= 1.0 => Some(slot as usize - 1),
        _ => None,
    }
}

/// The spell of a one-based slot of the pet book. The commands and modes after the abilities have none.
#[cfg(modern_retail_api)]
pub(crate) fn book_spell(sim: &SimState, slot: u32) -> Option<u32> {
    let index = usize::try_from(slot).ok()?.checked_sub(1)?;
    sim.pet.spells.get(index).map(|spell| spell.spell_id)
}

/// The pet spell in the one-based book slot at `position`.
pub(crate) fn slot_spell(state: &LuaState, position: i32) -> LuaResult<Option<PetSpell>> {
    let sim = borrow_state(state)?;
    Ok(book_index(state, position).and_then(|index| sim.pet.spells.get(index).cloned()))
}

/// The command or mode in the one-based book slot at `position`.
#[cfg(not(feature = "client-wrath"))]
fn slot_command(
    state: &LuaState,
    position: i32,
) -> LuaResult<Option<&'static actions::PetCommand>> {
    let sim = borrow_state(state)?;
    let index =
        book_index(state, position).and_then(|index| index.checked_sub(sim.pet.spells.len()));
    Ok(index.and_then(|index| book_commands(&sim).get(index)))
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
pub(crate) mod book_items {
    use super::{
        ACTIVE, ClientProfile, LuaResult, LuaState, PetSpell, Val, actions, create_string,
        slot_command, slot_spell,
    };
    use crate::lua_api::methods::table_get;

    /// `PET_ACTION_WAIT` -> `PET_WAIT_TEXTURE` (`Blizzard_ActionBar/Shared/PetActionBar.lua:3-12`).
    fn texture_global(command: &actions::PetCommand) -> String {
        let name = command.name.replacen("_ACTION_", "_", 1);
        format!("{}_TEXTURE", name.replacen("_MODE_", "_", 1))
    }

    /// The value of a global of the pet bar, for a command or a mode.
    fn command_global(
        state: &mut LuaState,
        global: fn(&actions::PetCommand) -> String,
    ) -> LuaResult<u32> {
        let globals = Val::Table(state.global);
        let value = match slot_command(state, 1)? {
            Some(command) => table_get(state, globals, &global(command)),
            None => Val::Nil,
        };
        state.push(value);
        Ok(1)
    }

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

    /// `name, subtext, spellID`. INFERRED: a command has only a name.
    pub(crate) fn name(state: &mut LuaState) -> LuaResult<u32> {
        if slot_command(state, 1)?.is_some() {
            return command_global(state, |command| command.name.into());
        }
        with_spell(state, |state, spell| {
            let name = create_string(state, &spell.name);
            let subtext = create_string(state, &spell.subtext);
            state.push(name);
            state.push(subtext);
            state.push(Val::Num(f64::from(spell.spell_id)));
            3
        })
    }

    /// `"PETACTION", petActionID`. VERIFIED on Mists: the packed action, and nothing for a slot
    /// outside the book. UNKNOWN on Era and Anniversary: the spell ID.
    pub(crate) fn info(state: &mut LuaState) -> LuaResult<u32> {
        let is_mists = ACTIVE == ClientProfile::Mists;
        let action = match (slot_spell(state, 1)?, slot_command(state, 1)?) {
            (Some(spell), _) if is_mists => actions::ability_action(spell.spell_id),
            (Some(spell), _) => spell.spell_id,
            (None, Some(command)) => command.action,
            (None, None) if is_mists => return Ok(0),
            (None, None) => {
                state.push(Val::Nil);
                return Ok(1);
            }
        };
        let kind = create_string(state, "PETACTION");
        state.push(kind);
        state.push(Val::Num(f64::from(action)));
        Ok(2)
    }

    pub(crate) fn texture(state: &mut LuaState) -> LuaResult<u32> {
        if slot_command(state, 1)?.is_some() {
            return command_global(state, texture_global);
        }
        with_spell(state, |state, spell| {
            state.push(Val::Num(f64::from(spell.icon)));
            1
        })
    }
}
