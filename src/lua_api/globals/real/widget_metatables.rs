//! Queries of the registered widget method tables, without allocating a frame.

#[cfg(feature = "client-retail")]
use crate::lua_api::globals::security::register_native_function_with_flags;
use crate::lua_api::methods::{call_function_state, table_get, widget_metatable};
use crate::lua_bridge::stack_val;
use crate::widget::WidgetType;
#[cfg(not(feature = "client-retail"))]
use rilua::LuaApiMut;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

#[cfg(feature = "client-retail")]
pub(crate) fn register(lua: &mut rilua::Lua) -> LuaResult<()> {
    // Retail 70688 native publication table: GetEditBoxMetatable, flag 3.
    register_native_function_with_flags(lua, "GetEditBoxMetatable", edit_box_metatable, 3)?;
    // Retail 70688 native publication table: GetButtonMetatable, flag 3.
    register_native_function_with_flags(lua, "GetButtonMetatable", button_metatable, 3)?;
    // VERIFIED: retail-12-1-5-70688.csv:5298; explicit argument semantics UNKNOWN.
    register_native_function_with_flags(lua, "GetFontStringMetatable", font_string_metatable, 3)?;
    #[cfg(feature = "retail-12-1-5")]
    register_native_function_with_flags(lua, "GetTextureMetatable", texture_metatable, 3)?;
    Ok(())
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

#[cfg(not(feature = "client-retail"))]
pub(crate) fn register(lua: &mut rilua::Lua) -> LuaResult<()> {
    LuaApiMut::register_function(lua, "GetFrameMetatable", frame_metatable)?;
    LuaApiMut::register_function(lua, "GetEditBoxMetatable", edit_box_metatable)?;
    LuaApiMut::register_function(lua, "GetButtonMetatable", button_metatable)?;
    LuaApiMut::register_function(lua, "GetFontStringMetatable", font_string_metatable)?;
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    LuaApiMut::register_function(lua, "GetTextureMetatable", texture_metatable)?;
    Ok(())
}

/// Preserve the explicit-object helper behavior; omission selects the cached type.
pub(crate) fn query_widget_metatable(state: &mut LuaState, kind: WidgetType) -> LuaResult<u32> {
    let object = stack_val(state, 1);
    let result = match object {
        Val::Nil => widget_metatable(state, kind)?,
        Val::Bool(false) if kind != WidgetType::Texture => Val::Nil,
        object => read_explicit_metatable(state, object, kind)?,
    };
    state.push(result);
    Ok(1)
}

fn read_explicit_metatable(state: &mut LuaState, object: Val, kind: WidgetType) -> LuaResult<Val> {
    let getmetatable = table_get(state, Val::Table(state.global), "getmetatable");
    let result = call_function_state(state, getmetatable, &[object])?;
    Ok(match result {
        Val::Bool(false) if kind != WidgetType::Texture => Val::Nil,
        result => result,
    })
}

#[cfg(not(feature = "client-wowforever"))]
fn font_string_metatable(state: &mut LuaState) -> LuaResult<u32> {
    query_widget_metatable(state, WidgetType::FontString)
}

#[cfg(feature = "client-wowforever")]
fn font_string_metatable(state: &mut LuaState) -> LuaResult<u32> {
    let metatable = widget_metatable(state, WidgetType::FontString)?;
    state.push(metatable);
    Ok(1)
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn texture_metatable(state: &mut LuaState) -> LuaResult<u32> {
    query_widget_metatable(state, WidgetType::Texture)
}

pub(crate) fn frame_metatable(state: &mut LuaState) -> LuaResult<u32> {
    query_widget_metatable(state, WidgetType::Frame)
}
