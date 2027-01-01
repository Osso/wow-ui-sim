use crate::lua_api::methods::borrow_state_mut;
use crate::lua_api::methods::frame_id_from_stack;
use rilua::LuaResult;
use rilua::vm::state::LuaState;

pub(in super::super) fn clear(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let mut sim = borrow_state_mut(state)?;
    if let Some(data) = sim.message_frames.get_mut(&id) {
        data.messages.clear();
        data.pending_wrath_messages.clear();
        data.scroll_offset = 0;
    }
    Ok(0)
}
