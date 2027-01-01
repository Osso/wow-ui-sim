use crate::lua_bridge::FromStack;
use rilua::LuaResult;
use rilua::vm::state::LuaState;
pub(super) use sim_quests::lua_api::globals::admin_movement::set_falling;
pub(super) use sim_quests::lua_api::globals::admin_movement::set_flying;
pub(super) use sim_quests::lua_api::globals::admin_movement::set_moving;
pub(super) use sim_quests::lua_api::globals::admin_movement::set_swimming;

pub(super) fn set_mounted(state: &mut LuaState) -> LuaResult<u32> {
    let v = bool::from_stack(state, 1)?;
    crate::c_api::mount_summon::supply_mounted(state, v)?;
    Ok(0)
}
