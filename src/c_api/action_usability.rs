//! Usability of the spell, spellbook and action queries.
//! See `docs/specs/spell-usability.md`.

use crate::c_api::spell_affordability::lacks_power;
use crate::lua_api::SimState;
use crate::lua_api::globals::spellbook_data::player_knows_spell;
use crate::lua_api::methods::borrow_state;
use crate::lua_bridge::stack_val;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

/// Host-supplied classification used by action-button presentation.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ActionUsability {
    #[default]
    Usable,
    InsufficientPower,
    Unusable,
}

/// Spell queries: a spell needs spell data, not membership. INFERRED (answer 186, part 2): the
/// client can evaluate a spell that the player has not learned.
pub(crate) fn spell_usability(sim: &SimState, spell_id: u32) -> ActionUsability {
    let has_data = crate::spell_lookup::get_spell(spell_id).is_some();
    classify_spell(sim, spell_id, has_data)
}

/// Action slots and spell book items: an unknown spell without a known replacement is unusable
/// before the power check. The membership gate of actions is VERIFIED, the result INFERRED.
pub(crate) fn member_spell_usability(sim: &SimState, spell_id: u32) -> ActionUsability {
    classify_spell(sim, spell_id, is_member(sim, spell_id))
}

/// A supplied classification replaces the rule. Else eligibility comes first and then power. A
/// running cooldown does not change the result.
fn classify_spell(sim: &SimState, spell_id: u32, admitted: bool) -> ActionUsability {
    if let Some(&supplied) = sim.spell_action_usability.get(&spell_id) {
        return supplied;
    }
    if !admitted || lacks_reagent(sim, spell_id) {
        return ActionUsability::Unusable;
    }
    if lacks_power(sim, spell_id) {
        ActionUsability::InsufficientPower
    } else {
        ActionUsability::Usable
    }
}

fn is_member(sim: &SimState, spell_id: u32) -> bool {
    knows(sim, spell_id) || knows(sim, replacement(sim, spell_id))
}

fn knows(sim: &SimState, spell_id: u32) -> bool {
    player_knows_spell(sim, spell_id) || sim.pet_spells.contains(&spell_id)
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn replacement(sim: &SimState, spell_id: u32) -> u32 {
    crate::c_api::c_spell::effective_player_spell(sim, spell_id)
}

/// These clients have no spell replacement input in the simulator.
#[cfg(not(any(feature = "retail-12-1-5", feature = "client-wowforever")))]
fn replacement(_sim: &SimState, spell_id: u32) -> u32 {
    spell_id
}

#[cfg(modern_retail_api)]
fn lacks_reagent(sim: &SimState, spell_id: u32) -> bool {
    crate::c_api::c_spell_counts::lacks_reagent(sim, spell_id)
}

/// These clients have no reagent input in the simulator.
#[cfg(not(modern_retail_api))]
fn lacks_reagent(_sim: &SimState, _spell_id: u32) -> bool {
    false
}

/// Returns `(isUsable, insufficientPower)` to Lua.
pub(crate) fn push_usability(state: &mut LuaState, usability: ActionUsability) -> u32 {
    state.push(Val::Bool(usability == ActionUsability::Usable));
    state.push(Val::Bool(usability == ActionUsability::InsufficientPower));
    2
}

fn classify_action(sim: &SimState, slot: u32) -> ActionUsability {
    if let Some(&spell_id) = sim.action_bars.get(&slot) {
        return member_spell_usability(sim, spell_id);
    }
    if sim.action_outfits.contains_key(&slot)
        || sim.action_macros.contains_key(&slot)
        || sim.action_collections.contains_key(&slot)
    {
        return ActionUsability::Usable;
    }
    ActionUsability::Unusable
}

pub(crate) fn is_usable_action(state: &mut LuaState) -> LuaResult<u32> {
    let slot = match stack_val(state, 1) {
        Val::Num(number) if number >= 0.0 => Some(number as u32),
        _ => None,
    };
    let classification = {
        let sim = borrow_state(state)?;
        slot.map(|slot| classify_action(&sim, slot))
            .unwrap_or(ActionUsability::Unusable)
    };
    Ok(push_usability(state, classification))
}
