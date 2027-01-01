//! The pet spellbook: `HasPetSpells` and the book argument `"pet"` of the spellbook globals.
//!
//! The rows are `SimState.pet.spells`, thus they go away with the pet. VERIFIED on Mists (clean-room
//! answer 162), UNKNOWN on Era: the book keeps the order of the rows and counts passive spells. On
//! Mists the commands and modes of the pet follow.

pub mod actions;

use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::methods::borrow_state;
#[cfg(classic_client_api)]
use crate::lua_api::methods::create_string;
use crate::lua_api::state::{PetSpell, SimState};
use crate::lua_bridge::stack_val;
use rilua::LuaResult;
use rilua::Val;
use rilua::vm::state::LuaState;

/// VERIFIED on Mists: the pet book has the commands. INFERRED: only with a summoned pet.
pub fn book_commands(sim: &SimState) -> &'static [actions::PetCommand] {
    if ACTIVE == ClientProfile::Mists && sim.pet.is_present() {
        &actions::BOOK_COMMANDS
    } else {
        &[]
    }
}

pub fn book_index(state: &LuaState, position: i32) -> Option<usize> {
    match stack_val(state, position) {
        Val::Num(slot) if slot >= 1.0 => Some(slot as usize - 1),
        _ => None,
    }
}

/// The pet spell in the one-based book slot at `position`.
pub fn slot_spell(state: &LuaState, position: i32) -> LuaResult<Option<PetSpell>> {
    let sim = borrow_state(state)?;
    Ok(book_index(state, position).and_then(|index| sim.pet.spells.get(index).cloned()))
}

/// The command or mode in the one-based book slot at `position`.
#[cfg(not(feature = "client-wrath"))]
pub fn slot_command(
    state: &LuaState,
    position: i32,
) -> LuaResult<Option<&'static actions::PetCommand>> {
    let sim = borrow_state(state)?;
    let index =
        book_index(state, position).and_then(|index| index.checked_sub(sim.pet.spells.len()));
    Ok(index.and_then(|index| book_commands(&sim).get(index)))
}

/// The spellbook item globals of Mists, Era and Anniversary with the pet book.
#[cfg(classic_client_api)]
pub mod book_items {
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
    pub fn name(state: &mut LuaState) -> LuaResult<u32> {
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
    pub fn info(state: &mut LuaState) -> LuaResult<u32> {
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

    pub fn texture(state: &mut LuaState) -> LuaResult<u32> {
        if slot_command(state, 1)?.is_some() {
            return command_global(state, texture_global);
        }
        with_spell(state, |state, spell| {
            state.push(Val::Num(f64::from(spell.icon)));
            1
        })
    }
}
