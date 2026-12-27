//! `IsHarmfulSpell`, `IsHelpfulSpell` and `IsPassiveSpell` of Mists, Wrath, Era and Anniversary.
//!
//! The argument is `(slot, bookType)` or a spell name. VERIFIED on Mists (clean room answer 324, A6 and
//! C): the class and the attribute are those of `C_Spell`, and an argument without a spell gives no
//! value. INFERRED on Era and Anniversary, UNKNOWN on Wrath. INFERRED: the client reads a number
//! without a book as a name; here it stays the ID of a spell. Retail, PTR and Forever have no such
//! globals.

use crate::c_api::c_spell::{SpellTargeting, has_passive_attribute, spell_targeting};
use crate::lua_api::SimState;
use crate::lua_api::methods::borrow_state;
#[cfg(not(feature = "client-wrath"))]
use rilua::Val;
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult};

pub(crate) fn register_all(lua: &mut rilua::Lua) -> crate::Result<()> {
    LuaApiMut::register_function(lua, "IsHarmfulSpell", is_harmful_spell)?;
    LuaApiMut::register_function(lua, "IsHelpfulSpell", is_helpful_spell)?;
    LuaApiMut::register_function(lua, "IsPassiveSpell", is_passive_spell)?;
    Ok(())
}

fn is_harmful_spell(state: &mut LuaState) -> LuaResult<u32> {
    push_spell_test(state, "IsHarmfulSpell", |sim, spell| {
        spell_targeting(sim, spell) == Some(SpellTargeting::Harmful)
    })
}

fn is_helpful_spell(state: &mut LuaState) -> LuaResult<u32> {
    push_spell_test(state, "IsHelpfulSpell", |sim, spell| {
        spell_targeting(sim, spell) == Some(SpellTargeting::Helpful)
    })
}

/// A row of the pet book has its own passive mark, which the host supplies.
fn is_passive_spell(state: &mut LuaState) -> LuaResult<u32> {
    push_spell_test(state, "IsPassiveSpell", |sim, spell| {
        let mut pet_spells = sim.pet.spells.iter();
        has_passive_attribute(sim, spell)
            || pet_spells.any(|row| row.spell_id == spell && row.passive)
    })
}

fn push_spell_test(
    state: &mut LuaState,
    function: &str,
    test: impl Fn(&SimState, u32) -> bool,
) -> LuaResult<u32> {
    let Some(spell) = spell_argument(state, function)? else {
        return Ok(0);
    };
    let result = test(&*borrow_state(state)?, spell);
    state.push(result_value(result));
    Ok(1)
}

#[cfg(feature = "client-wrath")]
use super::wrath_globals::flag as result_value;
#[cfg(feature = "client-wrath")]
use super::wrath_spell_slots::spell_id_argument as spell_argument;

#[cfg(not(feature = "client-wrath"))]
fn result_value(result: bool) -> Val {
    Val::Bool(result)
}

#[cfg(not(feature = "client-wrath"))]
fn spell_argument(state: &mut LuaState, _function: &str) -> LuaResult<Option<u32>> {
    use super::pet_spell_book::{is_pet_book, slot_spell};
    use crate::lua_api::globals::combat_verbs::spell_id_for_spellbook_slot;
    use crate::lua_bridge::stack_val;

    if is_pet_book(state, 2) {
        return Ok(slot_spell(state, 1)?.map(|spell| spell.spell_id));
    }
    if matches!(stack_val(state, 2), Val::Nil) {
        return Ok(crate::c_api::c_spell::resolve_spell_argument(state, 1));
    }
    Ok(match stack_val(state, 1) {
        Val::Num(slot) if slot >= 1.0 => spell_id_for_spellbook_slot(state, slot as u32),
        _ => None,
    })
}
