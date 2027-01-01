//! Display scale getters backed by host display model inputs.

use crate::lua_api::methods::borrow_state;
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val};

fn default_scale(lua: &mut LuaState) -> LuaResult<u32> {
    let value = borrow_state(lua)?.display_scale_inputs.0;
    lua.push(Val::Num(value));
    Ok(1)
}

fn min_render_scale(lua: &mut LuaState) -> LuaResult<u32> {
    let value = borrow_state(lua)?.display_scale_inputs.1;
    lua.push(Val::Num(value));
    Ok(1)
}

fn max_render_scale(lua: &mut LuaState) -> LuaResult<u32> {
    let value = borrow_state(lua)?.display_scale_inputs.2;
    lua.push(Val::Num(value));
    Ok(1)
}

// R88h204; Retail and Forever ScreenDocumentation.lua:29–37.
#[cfg(not(feature = "client-wrath"))]
fn screen_dpi_scale(lua: &mut LuaState) -> LuaResult<u32> {
    let state = borrow_state(lua)?;
    let (current, reference) = state.screen_dpi_sizes;
    let scale = if current == 0 || reference == 0 {
        1.0
    } else {
        state.screen_dpi_scale * (current as f32 / reference as f32)
    };
    drop(state);
    lua.push(Val::Num(f64::from(scale)));
    Ok(1)
}

pub fn register(lua: &mut rilua::Lua) -> crate::Result<()> {
    #[cfg(not(feature = "client-wrath"))]
    lua.register_function("GetScreenDPIScale", screen_dpi_scale)?;
    lua.register_function("GetDefaultScale", default_scale)?;
    lua.register_function("GetMinRenderScale", min_render_scale)?;
    lua.register_function("GetMaxRenderScale", max_render_scale)?;
    Ok(())
}
