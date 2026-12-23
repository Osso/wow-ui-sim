//! Keyring globals of the classic clients. Keys are the contents of container -2.

use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::methods::borrow_state;
use crate::lua_api::state::classic_bag_layout::{KEYRING_CONTAINER, layout};
use crate::lua_bridge::FromStack;
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val, runtime_error};

pub(crate) fn register_all(lua: &mut rilua::Lua) -> crate::Result<()> {
    if layout().is_none() {
        return Ok(());
    }
    LuaApiMut::register_function(lua, "HasKey", has_key)?;
    LuaApiMut::register_function(
        lua,
        "KeyRingButtonIDToInvSlotID",
        keyring_button_id_to_inv_slot_id,
    )?;
    // The 12340 FrameXML does not call `IsKeyRingEnabled`.
    if ACTIVE != ClientProfile::Wrath {
        LuaApiMut::register_function(lua, "IsKeyRingEnabled", is_keyring_enabled)?;
    }
    Ok(())
}

/// The 12340 client answers 1 or nil; the other classic clients a boolean.
fn has_key(state: &mut LuaState) -> LuaResult<u32> {
    let has_key = borrow_state(state)?
        .bag_items
        .keys()
        .any(|&(container, _)| container == KEYRING_CONTAINER);
    state.push(match (ACTIVE, has_key) {
        (ClientProfile::Wrath, true) => Val::Num(1.0),
        (ClientProfile::Wrath, false) => Val::Nil,
        _ => Val::Bool(has_key),
    });
    Ok(1)
}

fn keyring_button_id_to_inv_slot_id(state: &mut LuaState) -> LuaResult<u32> {
    let id = i32::from_stack(state, 1)?;
    let base = layout()
        .ok_or_else(|| runtime_error("classic keyring global on a modern client"))?
        .keyring_inventory_base;
    state.push(Val::Num(f64::from(base + id)));
    Ok(1)
}

fn is_keyring_enabled(state: &mut LuaState) -> LuaResult<u32> {
    let enabled = layout().is_some_and(|layout| layout.keyring_enabled);
    state.push(Val::Bool(enabled));
    Ok(1)
}
