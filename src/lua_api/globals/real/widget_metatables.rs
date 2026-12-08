//! Queries of the registered widget method tables, without allocating a frame.

use crate::lua_api::globals::security::register_native_function_with_flags;
use crate::lua_api::methods::widget_metatable;
use crate::widget::WidgetType;
use rilua::LuaResult;
use rilua::vm::state::LuaState;

pub(crate) fn register(lua: &mut rilua::Lua) -> LuaResult<()> {
    // Retail 70688 native publication table: GetEditBoxMetatable, flag 3.
    register_native_function_with_flags(lua, "GetEditBoxMetatable", edit_box_metatable, 3)?;
    // Retail 70688 native publication table: GetButtonMetatable, flag 3.
    register_native_function_with_flags(lua, "GetButtonMetatable", button_metatable, 3)
}

fn button_metatable(state: &mut LuaState) -> LuaResult<u32> {
    let metatable = widget_metatable(state, WidgetType::Button)?;
    state.push(metatable);
    Ok(1)
}

fn edit_box_metatable(state: &mut LuaState) -> LuaResult<u32> {
    let metatable = widget_metatable(state, WidgetType::EditBox)?;
    state.push(metatable);
    Ok(1)
}
