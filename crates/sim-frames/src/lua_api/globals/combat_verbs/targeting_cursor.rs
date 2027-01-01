use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::game_data;
use rilua::LuaResult;
use rilua::Val;
use rilua::vm::state::LuaState;
pub(crate) use sim_base::lua_api::globals::combat_verbs::targeting_cursor::HAS_CURSOR;
pub(crate) use sim_base::lua_api::globals::combat_verbs::targeting_cursor::cancel;
pub(crate) use sim_base::lua_api::globals::combat_verbs::targeting_cursor::waiting_spell;

/// `SpellCanTargetItem()`: whether the waiting spell takes an item of the player.
pub fn spell_can_target_item(state: &mut LuaState) -> LuaResult<u32> {
    let takes = waiting_spell(state)?.is_some_and(game_data::spell_takes_item);
    state.push(Val::Bool(takes));
    Ok(1)
}

/// `SpellCanTargetItemID()`: whether the waiting spell takes the ID of an item.
pub fn spell_can_target_item_id(state: &mut LuaState) -> LuaResult<u32> {
    let takes = waiting_spell(state)?.is_some_and(game_data::spell_takes_item_id);
    state.push(Val::Bool(takes));
    Ok(1)
}

/// `SpellIsTargeting()`. An order of the pet that waits for a click is no spell.
pub fn spell_is_targeting(state: &mut LuaState) -> LuaResult<u32> {
    let waits = waiting_spell(state)?.is_some();
    state.push(Val::Bool(waits));
    Ok(1)
}

/// `SpellStopTargeting()`: whether a cast waited. On Forever, Back and Escape also end the pending
/// order of the pet with it.
pub fn spell_stop_targeting(state: &mut LuaState) -> LuaResult<u32> {
    if !HAS_CURSOR {
        return Ok(0);
    }
    let stopped_order =
        ACTIVE == ClientProfile::WowForever && crate::c_api::pet_orders::cancel_move_to(state)?;
    let stopped_cast = cancel(state)?;
    state.push(Val::Bool(stopped_order || stopped_cast));
    Ok(1)
}
