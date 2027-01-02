//! The active auto repeat, as Auto Shot and Shoot. The client table has the flag of each such spell.
//! Its shots are not modelled. See `docs/specs/spell-targeting-cursor.md`.

use crate::lua_api::SimState;
use crate::lua_api::globals::combat_verbs::targeting_cursor;
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
#[cfg(not(feature = "client-wrath"))]
use crate::lua_api::methods::borrow_state;
use crate::lua_api::methods::borrow_state_mut;
use crate::spell_lookup;
use rilua::LuaResult;
#[cfg(not(feature = "client-wrath"))]
use rilua::Val;
use rilua::vm::state::LuaState;
#[cfg(modern_retail_api)]
use sim_base::c_api::c_spell::auto_repeat::stop_auto_repeat;
pub(crate) use sim_base::c_api::c_spell::auto_repeat::stop_if_active;
use sim_data_profile::spell_table::SpellFlag;

#[cfg(not(feature = "client-wrath"))]
pub(super) fn is_auto_repeat_spell(state: &mut LuaState) -> LuaResult<u32> {
    let spell = super::read_strict_spell_argument(state, "C_Spell.IsAutoRepeatSpell")?;
    let active = borrow_state(state)?.ranged_slot.active_repeat_spell;
    state.push(Val::Bool(active.is_some() && spell == active));
    Ok(1)
}

/// PTR and Forever document it. The documentation of Retail 12.1.5 does not have it.
#[cfg(modern_retail_api)]
pub(super) fn cancel_auto_repeat_spell(state: &mut LuaState) -> LuaResult<u32> {
    let cancelled = stop_auto_repeat(state)?;
    state.push(Val::Bool(cancelled));
    Ok(1)
}

/// A change from one spell to another sends a second START without a STOP, and the spell that is
/// already active sends nothing. VERIFIED on Forever and Mists (clean room answer 335, 1d).
pub(crate) fn start_auto_repeat(state: &mut LuaState, spell_id: u32) -> LuaResult<()> {
    let previous = borrow_state_mut(state)?
        .ranged_slot
        .active_repeat_spell
        .replace(spell_id);
    if previous != Some(spell_id) {
        dispatch_event_now(state, "START_AUTOREPEAT_SPELL", &[])?;
    }
    Ok(())
}

const SHOOT: u32 = 5019;

/// Another spell of the player ends Shoot, and Auto Shot goes on. INFERRED; the place of the event
/// after the send too.
pub(crate) fn stop_shoot(state: &mut LuaState) -> LuaResult<()> {
    stop_if_active(state, SHOOT).map(drop)
}

/// The item types that the repeat needs, if the player wears none of them.
pub(crate) fn missing_weapon(sim: &SimState, spell_id: u32) -> Option<&'static str> {
    let (types, is_met) = crate::spell_requirements::worn_types(sim, spell_id)?;
    (can_repeat(spell_id) && !is_met).then_some(types)
}

/// A client without the cursor rules has another cast order, which has no auto repeat here.
pub(crate) fn can_repeat(id: u32) -> bool {
    targeting_cursor::HAS_CURSOR && spell_lookup::has_flag(id, SpellFlag::AutoRepeat)
}
