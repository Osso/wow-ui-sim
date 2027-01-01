//! `C_ActionBar.IsHelpfulAction` and `IsHarmfulAction`. VERIFIED on Retail, PTR, Forever and Mists (clean
//! room answer 324, B); INFERRED on Era and Anniversary; UNKNOWN on Wrath, which has the rule of
//! Mists. See `docs/specs/spell-class.md`.

use super::{push_bool, stack_slot};
use crate::c_api::action_macros::{
    MacroTarget, macro_at_action_slot, resolve_slot_macro, target_without_macro,
};
use crate::c_api::c_spell::{SpellTargeting, action_targeting, spell_targeting};
use crate::lua_api::SimState;
use crate::lua_api::methods::borrow_state;
use crate::lua_bridge::stack_val;
use crate::spell_lookup::has_flag;
use rilua::LuaResult;
#[cfg(feature = "client-wrath")]
use rilua::Val;
use rilua::vm::state::LuaState;
use sim_data_profile::spell_table::SpellFlag;

/// `(slot, useNeutral)`: `useNeutral` is the result for a spell that is not harmful or helpful.
pub(super) fn is_helpful_action(state: &mut LuaState) -> LuaResult<u32> {
    let helpful = {
        let sim = borrow_state(state)?;
        match slot_action(&sim, stack_slot(state)) {
            Some(spell) => {
                let class = spell.and_then(|spell| spell_targeting(&sim, spell));
                answer(state, class, SpellTargeting::Helpful)
            }
            None => false,
        }
    };
    push_bool(state, helpful)
}

/// As [`is_helpful_action`]; a macro counts only with an attack as its current spell.
pub(super) fn is_harmful_action(state: &mut LuaState) -> LuaResult<u32> {
    let attack = macro_attack(state)?;
    let harmful = {
        let sim = borrow_state(state)?;
        match attack
            .map(Some)
            .or_else(|| slot_action(&sim, stack_slot(state)))
        {
            Some(spell) => {
                let class = spell.and_then(|spell| action_targeting(&sim, spell));
                answer(state, class, SpellTargeting::Harmful)
            }
            None => false,
        }
    };
    push_bool(state, harmful)
}

fn answer(state: &LuaState, class: Option<SpellTargeting>, expected: SpellTargeting) -> bool {
    match class {
        Some(class) => class == expected,
        None => stack_val(state, 2).is_truthy(),
    }
}

/// The current spell of a slot with a spell or an item. `None` is another slot; `Some(None)` is an item
/// without a use spell. INFERRED: a mount is no spell here.
fn slot_action(sim: &SimState, slot: Option<u32>) -> Option<Option<u32>> {
    let slot = slot.filter(|&slot| macro_at_action_slot(sim, slot).is_none())?;
    let target = target_without_macro(sim, slot)?;
    Some(target.spell())
}

/// The current spell of the macro in the slot, if it is an attack.
fn macro_attack(state: &mut LuaState) -> LuaResult<Option<u32>> {
    let Some(slot) = stack_slot(state) else {
        return Ok(None);
    };
    let Some((_, resolved)) = resolve_slot_macro(state, slot)? else {
        return Ok(None);
    };
    let spell = resolved.target().and_then(MacroTarget::spell);
    Ok(spell.filter(|&spell| has_flag(spell, SpellFlag::AttackAction)))
}

/// Whether the current spell of the slot is the melee attack, whose first effect is Attack. The flag
/// also has the ranged attacks, which repeat.
fn is_melee_attack(state: &mut LuaState) -> LuaResult<bool> {
    let attack = macro_attack(state)?;
    let sim = borrow_state(state)?;
    let spell = attack.or_else(|| slot_action(&sim, stack_slot(state)).flatten());
    Ok(spell.is_some_and(|spell| {
        has_flag(spell, SpellFlag::AttackAction) && !has_flag(spell, SpellFlag::AutoRepeat)
    }))
}

pub(super) fn is_attack_action(state: &mut LuaState) -> LuaResult<u32> {
    let attack = is_melee_attack(state)?;
    push_bool(state, attack)
}

/// The global of Wrath gives 1 or nil.
#[cfg(feature = "client-wrath")]
pub(super) fn is_attack_action_flag(state: &mut LuaState) -> LuaResult<u32> {
    let attack = is_melee_attack(state)?;
    state.push(if attack { Val::Num(1.0) } else { Val::Nil });
    Ok(1)
}
