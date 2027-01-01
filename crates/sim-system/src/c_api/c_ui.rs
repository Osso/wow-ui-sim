use crate::lua_api::methods::borrow_state_mut;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
use crate::lua_api::methods::{borrow_state, frame_ref};
use crate::lua_bridge::table_set_rust_fn_static;
use rilua::LuaResult;
use rilua::vm::state::LuaState;
pub(crate) use sim_base::c_api::c_ui::reload_refused;

pub fn register(state: &mut LuaState) -> LuaResult<()> {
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

pub fn register_globals(lua: &mut rilua::Lua) -> LuaResult<()> {
    rilua::LuaApiMut::register_function(lua, "ReloadUI", request_reload)?;
    // Forever ClientDocumentation.lua:99; selected SettingsPanel.lua:411.
    #[cfg(ptr_forever_api)]
    rilua::LuaApiMut::register_function(lua, "UIReload", request_reload)?;
    Ok(())
}

pub(crate) fn request_reload(state: &mut LuaState) -> LuaResult<u32> {
    if !reload_refused(state)? {
        borrow_state_mut(state)?.ui_reload_requested = true;
    }
    Ok(0)
}
