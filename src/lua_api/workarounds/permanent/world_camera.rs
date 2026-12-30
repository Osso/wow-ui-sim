//! Camera commands without an effect: the simulator has no 3D world, so it has no camera.
//!
//! Each name is in the captures of its client and has a caller there: the camera bindings of the
//! client's binding file, or the camera slash and gamepad code.

use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult};

const CAMERA_COMMANDS: &[&str] = &[
    "CameraZoomIn",
    "CameraZoomOut",
    "CenterCamera",
    "FlipCameraYaw",
    "MoveViewDownStart",
    "MoveViewDownStop",
    "MoveViewInStart",
    "MoveViewInStop",
    "MoveViewLeftStart",
    "MoveViewLeftStop",
    "MoveViewOutStart",
    "MoveViewOutStop",
    "MoveViewRightStart",
    "MoveViewRightStop",
    "MoveViewUpStart",
    "MoveViewUpStop",
    "NextView",
    "PrevView",
    "ResetView",
    "SaveView",
    "SetView",
    #[cfg(any(feature = "client-mists", feature = "client-wrath"))]
    "VehicleCameraZoomIn",
    #[cfg(any(feature = "client-mists", feature = "client-wrath"))]
    "VehicleCameraZoomOut",
];

pub(super) fn apply_bootstrap(lua: &mut rilua::Lua) -> crate::Result<()> {
    for &command in CAMERA_COMMANDS {
        LuaApiMut::register_function(lua, command, no_camera)?;
    }
    Ok(())
}

fn no_camera(_state: &mut LuaState) -> LuaResult<u32> {
    Ok(0)
}
