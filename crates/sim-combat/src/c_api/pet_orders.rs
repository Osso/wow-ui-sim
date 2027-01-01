//! Forever pet move-to confirmation state, separate from spell targeting and
//! dragged cursor payloads. The selected gamepad UI confirms through a screen
//! click. This models the pending command, not a world position or pet movement.

use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::methods::{borrow_state, borrow_state_mut};
use crate::lua_bridge::table_set_rust_fn_static;
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val};
pub(crate) use sim_base::c_api::pet_orders::begin_move_to;
use sim_base::c_api::pet_orders::set_pending;

pub fn register_all(lua: &mut rilua::Lua) -> crate::Result<()> {
    if !matches!(ACTIVE, ClientProfile::Ptr | ClientProfile::WowForever) {
        return Ok(());
    }
    let state = lua.state_mut();
    let namespace = super::ensure_namespace(state, "C_PetInfo")?;
    table_set_rust_fn_static(
        state,
        namespace,
        "IsPetOrderMoveToPending",
        is_pet_order_move_to_pending,
    )?;
    Ok(())
}

fn is_pet_order_move_to_pending(state: &mut LuaState) -> LuaResult<u32> {
    let pending = borrow_state(state)?.pet.move_to_pending;
    state.push(Val::Bool(pending));
    Ok(1)
}

pub fn begin_screen_click(state: &mut LuaState) -> LuaResult<()> {
    let mut sim = borrow_state_mut(state)?;
    sim.pet.move_to_screen_click_started = sim.pet.move_to_pending;
    Ok(())
}

pub fn confirm_screen_click(state: &mut LuaState) -> LuaResult<()> {
    let confirming = {
        let mut sim = borrow_state_mut(state)?;
        let confirming = sim.pet.move_to_pending && sim.pet.move_to_screen_click_started;
        sim.pet.move_to_screen_click_started = false;
        confirming
    };
    if confirming {
        set_pending(state, false)?;
    }
    Ok(())
}
