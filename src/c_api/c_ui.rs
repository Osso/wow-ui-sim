//! Owner-serviced UI lifecycle requests, shared with the legacy ReloadUI global.

use crate::lua_api::globals::real::protected_globals::refused_inside;
use crate::lua_api::methods::borrow_state_mut;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
use crate::lua_api::methods::{borrow_state, frame_ref};
use crate::lua_bridge::table_set_rust_fn_static;
use rilua::LuaResult;
use rilua::vm::state::LuaState;

pub(crate) fn register(state: &mut LuaState) -> LuaResult<()> {
    let namespace = super::ensure_namespace(state, "C_UI")?;
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    {
        // UIDocumentation: byte-identical Retail/Forever blocks. Original consumers:
        // Blizzard_PingUI and Blizzard_RadialWheel (InputUtil.GetCursorPosition).
        table_set_rust_fn_static(state, namespace, "GetUIParent", |state| {
            push_named_frame(state, "UIParent")
        })?;
        table_set_rust_fn_static(state, namespace, "GetWorldFrame", |state| {
            push_named_frame(state, "WorldFrame")
        })?;
    }
    table_set_rust_fn_static(state, namespace, "Reload", request_reload)
}

/// The engine-owned frame registered under `name`, independent of the global.
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn push_named_frame(state: &mut LuaState, name: &str) -> LuaResult<u32> {
    let id = borrow_state(state)?
        .widgets
        .get_id_by_name(name)
        .ok_or_else(|| rilua::runtime_error(format!("C_UI: {name} does not exist")))?;
    let frame = frame_ref(state, id)?;
    state.push(frame);
    Ok(1)
}

pub(crate) fn register_globals(lua: &mut rilua::Lua) -> LuaResult<()> {
    rilua::LuaApiMut::register_function(lua, "ReloadUI", request_reload)?;
    // Forever ClientDocumentation.lua:99; selected SettingsPanel.lua:411.
    #[cfg(feature = "client-wowforever")]
    rilua::LuaApiMut::register_function(lua, "UIReload", request_reload)?;
    Ok(())
}

pub(crate) fn request_reload(state: &mut LuaState) -> LuaResult<u32> {
    if !reload_refused(state)? {
        borrow_state_mut(state)?.ui_reload_requested = true;
    }
    Ok(0)
}

/// In the world, add-on code can reload only while a script or a binding of a key or a mouse
/// button runs (VERIFIED, clean room 455 and 554).
pub(crate) fn reload_refused(state: &mut LuaState) -> LuaResult<bool> {
    Ok(crate::lua_api::methods::borrow_state(state)?.in_world
        && refused_inside(state, "C_UI.Reload")?)
}
