//! Glue-only members of Retail, PTR and Forever: camera steps, the paid-service flag, random
//! names and the auxiliary models.

use super::MAX_CHARACTER_CREATE_CAMERA_ZOOM;
use crate::c_api::helpers::read_untainted_signed32_argument;
use crate::lua_api::methods::borrow_state_mut;
use crate::lua_bridge::stack_val;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, RustFn, Val};

const ZOOM_CAMERA_USAGE: &str =
    "Usage: C_CharacterCreation.ZoomCamera(zoomAmount, zoomTime, force)";
pub const MEMBERS: &[(&str, RustFn)] = &[
    ("ZoomCamera", zoom_camera),
    ("SetPaidService", set_paid_service),
];

/// The stored zoom is the target of the camera motion, which has no model here. `force` skips
/// the limits, and its zoom does not count as a zoom of the player (clean-room answer 357).
fn zoom_camera(state: &mut LuaState) -> LuaResult<u32> {
    let amount = read_untainted_signed32_argument(state, 1, "ZoomCamera", ZOOM_CAMERA_USAGE)?;
    let force = is_true(state, 3);
    let mut sim = borrow_state_mut(state)?;
    let mut zoom = sim.character_create_camera_zoom.saturating_add(amount);
    if !force {
        zoom = zoom.clamp(0, MAX_CHARACTER_CREATE_CAMERA_ZOOM);
    }
    if zoom != sim.character_create_camera_zoom {
        sim.character_create_camera_zoom = zoom;
        sim.character_create_camera_zoom_is_custom = !force;
    }
    Ok(0)
}

fn is_true(state: &LuaState, index: i32) -> bool {
    !matches!(stack_val(state, index), Val::Nil | Val::Bool(false))
}

fn set_paid_service(state: &mut LuaState) -> LuaResult<u32> {
    let is_paid = is_true(state, 1);
    borrow_state_mut(state)?.character_creation.is_paid_service = is_paid;
    Ok(0)
}
