use crate::lua_api::methods::borrow_state;
use rilua::LuaResult;
use rilua::vm::state::LuaState;

pub fn self_rank_index(state: &mut LuaState) -> LuaResult<Option<i32>> {
    let world = &borrow_state(state)?.world;
    if world.guild_name.is_none() {
        return Ok(None);
    }
    Ok(world.guild_members.first().map(|m| m.rank_index))
}
