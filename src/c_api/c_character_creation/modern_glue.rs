//! Glue-only members of Retail, PTR and Forever: camera steps, the paid-service flag, random
//! names and the auxiliary models.

use super::{MAX_CHARACTER_CREATE_CAMERA_ZOOM, random_names};
use crate::c_api::helpers::read_untainted_signed32_argument;
use crate::c_api::permanent_shims::character_create_aux_models;
use crate::lua_api::methods::{borrow_state_mut, table_set_static};
use crate::lua_bridge::{stack_val, table_set_rust_fn_static};
use rilua::vm::{gc::arena::GcRef, state::LuaState, table::Table};
use rilua::{LuaResult, RustFn, Val};

const ZOOM_CAMERA_USAGE: &str =
    "Usage: C_CharacterCreation.ZoomCamera(zoomAmount, zoomTime, force)";
const MEMBERS: &[(&str, RustFn)] = &[
    ("ZoomCamera", zoom_camera),
    ("SetPaidService", set_paid_service),
];

pub(super) fn update_registration(
    state: &mut LuaState,
    namespace: GcRef<Table>,
    is_glue: bool,
) -> LuaResult<()> {
    let members = [
        MEMBERS,
        random_names::MEMBERS,
        character_create_aux_models::MEMBERS,
    ];
    for &(name, function) in members.into_iter().flatten() {
        if is_glue {
            table_set_rust_fn_static(state, namespace, name, function)?;
        } else {
            table_set_static(state, Val::Table(namespace), name, Val::Nil);
        }
    }
    Ok(())
}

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
