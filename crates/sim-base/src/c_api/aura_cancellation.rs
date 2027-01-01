use crate::lua_api::game_data::AuraInfo;
use crate::lua_api::globals::real::shapeshift::{change_form, publish_auras};
use crate::lua_api::methods::borrow_state;
use rilua::LuaResult;
use rilua::vm::state::LuaState;

/// Removes the first buff of the player that matches.
pub fn cancel_matching(
    state: &mut LuaState,
    matches: impl Fn(&AuraInfo) -> bool,
) -> LuaResult<u32> {
    let index = borrow_state(state)?
        .player
        .buffs
        .iter()
        .position(|aura| aura.is_helpful && matches(aura));
    let Some(index) = index else {
        return Ok(0);
    };
    let auras = change_form(state, |sim| {
        sim.player.buffs.remove(index);
        sim.follow_form_buffs();
    })?;
    publish_auras(state, &auras)?;
    Ok(0)
}
