use crate::lua_api::methods::borrow_state_mut;
use rilua::LuaResult;
use rilua::vm::state::LuaState;

pub(super) fn imply_mouse_enabled_for_mouse_handler(
    state: &LuaState,
    frame_id: u64,
    handler_name: &str,
) -> LuaResult<()> {
    if !script_implies_enable_mouse(handler_name) {
        return Ok(());
    }
    borrow_state_mut(state)?.change_hit_grid_input(frame_id, |frame| frame.set_mouse_enabled(true));
    Ok(())
}

fn script_implies_enable_mouse(handler_name: &str) -> bool {
    matches!(
        handler_name,
        "OnEnter" | "OnLeave" | "OnMouseDown" | "OnMouseUp"
    )
}
