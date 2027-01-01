use crate::lua_api::methods::{borrow_state, borrow_state_mut};
use crate::lua_bridge::{FromStack, IntoStack, TableBuilder};
use rilua::LuaResult;
use rilua::vm::state::LuaState;

fn needs_fanfare(state: &mut LuaState) -> LuaResult<u32> {
    let item_id = u32::from_stack(state, 1)?;
    let needs = borrow_state(state)?
        .world
        .toy_fanfare
        .needs_fanfare(item_id);
    needs.into_stack(state)
}

fn clear_fanfare(state: &mut LuaState) -> LuaResult<u32> {
    let item_id = u32::from_stack(state, 1)?;
    borrow_state_mut(state)?.world.toy_fanfare.clear(item_id);
    Ok(0)
}

pub fn register_fanfare(builder: TableBuilder) -> LuaResult<TableBuilder> {
    builder
        .set_function("NeedsFanfare", needs_fanfare)?
        .set_function("ClearFanfare", clear_fanfare)
}
