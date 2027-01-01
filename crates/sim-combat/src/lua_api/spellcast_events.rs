//! Shared modeled player-cast payload; GUID spelling is simulator-specific.
use rilua::LuaResult;
use rilua::vm::state::LuaState;
#[cfg(not(feature = "client-wrath"))]
pub(crate) use sim_base::lua_api::spellcast_events::build_player_cast_event_args;
pub(crate) use sim_base::lua_api::spellcast_events::cast_guid;
pub(crate) use sim_base::lua_api::spellcast_events::cast_value;
pub(crate) use sim_base::lua_api::spellcast_events::clear_replaced_specialization;
pub(crate) use sim_base::lua_api::spellcast_events::fire_player_cast_event;
pub(crate) use sim_base::lua_api::spellcast_events::fire_player_cast_start;
pub(crate) use sim_base::lua_api::spellcast_events::player_cast_args;
pub(crate) use sim_base::lua_api::spellcast_events::spell_name_and_rank;

use crate::client_profile::ACTIVE;

use super::methods::create_string;
use super::script_helpers::fire_named_event_state;

/// The event of a cast of the pet. INFERRED: the payload is that of a player cast with the unit
/// `pet`.
#[cfg(not(feature = "client-wrath"))]
pub(crate) fn fire_pet_cast_event(state: &mut LuaState, event: &str, cast_id: u32, spell_id: u32) {
    let mut args = build_player_cast_event_args(state, event, cast_id, spell_id);
    args[0] = create_string(state, "pet");
    fire_named_event_state(state, event, &args);
}

/// A cast that ends before its time gives the global cooldown back. INFERRED: a player can cast at
/// once after a cancelled cast.
pub fn release_global_cooldown(state: &mut LuaState) -> LuaResult<()> {
    let released = super::methods::borrow_state_mut(state)?.gcd.take();
    if released.is_some() {
        super::globals::combat_verbs::recovery::CooldownNotice::without_spell().publish(state);
    }
    Ok(())
}

/// The player cancels the cast. VERIFIED on Mists (clean room request 106, item 4):
/// FAILED_QUIET, then STOP, without INTERRUPTED. INFERRED on the other Classic clients.
pub fn fire_player_cast_canceled(
    state: &mut LuaState,
    cast_id: u32,
    spell_id: u32,
) -> LuaResult<()> {
    // The Auto Attack marker has no spell and no global cooldown.
    if spell_id != 0 {
        release_global_cooldown(state)?;
    }
    if ACTIVE.shares_retail_12_api() {
        return fire_player_cast_interrupted(state, cast_id, spell_id);
    }
    fire_player_cast_event(state, "UNIT_SPELLCAST_FAILED_QUIET", cast_id, spell_id);
    fire_player_cast_event(state, "UNIT_SPELLCAST_STOP", cast_id, spell_id);
    #[cfg(any(feature = "client-wrath", classic_client_api))]
    super::globals::real::classic_crafting::cancel(state, cast_id)?;
    Ok(())
}

/// Self-cancel policy: interruption first, then STOP for non-interruption listeners.
fn fire_player_cast_interrupted(
    state: &mut LuaState,
    cast_id: u32,
    spell_id: u32,
) -> LuaResult<()> {
    let interrupted_by = {
        let sim = super::methods::borrow_state(state)?;
        super::globals::unit_misc::guid_for_unit(&sim, "player")
    };
    let [unit, guid, spell, bar_id] = player_cast_args(state, cast_id, spell_id);
    let actor = create_string(state, &interrupted_by);
    let actor = cast_value(state, spell_id, actor);
    fire_named_event_state(
        state,
        "UNIT_SPELLCAST_INTERRUPTED",
        &[unit, guid, spell, actor, bar_id],
    );
    // Recreate Lua values after callbacks; IDs still describe the canceled cast.
    let stopped = player_cast_args(state, cast_id, spell_id);
    fire_named_event_state(state, "UNIT_SPELLCAST_STOP", &stopped);
    Ok(())
}
