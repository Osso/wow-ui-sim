//! Held input and unsaved movement of the house editor.
//!
//! Evidence: clean-room answer 508, B8 to B10. The host draws the house, so it reads the
//! angles, the held directions and the layout requests from [`EditingInput`].

use super::editor::{MODE_BASIC, MODE_EXPERT, MODE_LAYOUT};
use super::exterior::EXTERIOR_CUSTOMIZATION_MODE;
use super::placed_decor::remove_selected;
use crate::c_api::helpers::{bad_argument, ensure_namespace};
use crate::lua_api::SimState;
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::{borrow_state, borrow_state_mut};
use crate::lua_bridge::{FromStack, stack_val, table_set_rust_fn_static};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, RustFn, Val};
pub use sim_base::c_api::c_housing::editing_input::LayoutRequest;
use sim_base::c_api::c_housing::editing_input::with_bits;

/// Degrees for an amount of one.
const ROTATION_STEP: f64 = 15.0;
/// `Enum.HousingPrecisionSubmode.Rotate`.
const ROTATE_SUBMODE: i32 = 1;
/// All values of `Enum.HousingIncrementType`, and the two of the scale.
const INCREMENT_TYPES: u32 = 0x3ff;
const SCALE_INCREMENTS: u32 = 256 | 512;
/// All values of `Enum.HousingLayoutCameraDirection`.
const CAMERA_DIRECTIONS: u32 = 0xf;
/// `Enum.HousingLayoutStairDirection.Up`.
const STAIR_UP: i32 = 0;

pub fn register(state: &mut LuaState) -> LuaResult<()> {
    let functions: &[(&str, &str, RustFn)] = &[
        ("C_HousingBasicMode", "RotateDecor", rotate_decor),
        ("C_HousingBasicMode", "RotateHouseExterior", rotate_exterior),
        ("C_HousingBasicMode", "CommitDecorMovement", commit_decor),
        ("C_HousingDecor", "CommitDecorMovement", commit_decor),
        ("C_HousingExpertMode", "CommitDecorMovement", commit_decor),
        (
            "C_HousingBasicMode",
            "CommitHouseExteriorPosition",
            commit_exterior,
        ),
        (
            "C_HousingExpertMode",
            "CommitHouseExteriorPosition",
            commit_exterior,
        ),
        ("C_HousingBasicMode", "RemoveSelectedDecor", remove_selected),
        (
            "C_HousingCleanupMode",
            "RemoveSelectedDecor",
            remove_selected,
        ),
        ("C_HousingDecor", "RemoveSelectedDecor", remove_selected),
        (
            "C_HousingExpertMode",
            "RemoveSelectedDecor",
            remove_selected,
        ),
        (
            "C_HousingExpertMode",
            "ResetPrecisionChanges",
            reset_precision,
        ),
        (
            "C_HouseExterior",
            "CancelActiveExteriorEditing",
            cancel_exterior,
        ),
        ("C_HousingExpertMode", "SelectNextRotationAxis", next_axis),
        (
            "C_HousingExpertMode",
            "SetPrecisionIncrementingActive",
            hold_increment,
        ),
        ("C_HousingLayout", "ConfirmStairChoice", confirm_stairs),
        ("C_HousingLayout", "MoveDraggedRoom", move_dragged_room),
        ("C_HousingLayout", "RotateFocusedRoom", rotate_focused_room),
        ("C_HousingLayout", "MoveLayoutCamera", move_camera),
        ("C_HousingLayout", "ZoomLayoutCamera", zoom_camera),
    ];
    for &(namespace, name, function) in functions {
        let table = ensure_namespace(state, namespace)?;
        table_set_rust_fn_static(state, table, name, function)?;
    }
    Ok(())
}

pub(super) fn editor_mode_is(sim: &SimState, mode: i32) -> bool {
    sim.housing.active_house_editor_mode == mode
}

fn exterior_is_selected(sim: &SimState) -> bool {
    sim.housing.editor_observations.basic_exterior_selected
}

fn decor_is_selected(sim: &SimState) -> bool {
    sim.housing.placed_decor.selected.is_some()
}

fn rotate_decor(state: &mut LuaState) -> LuaResult<u32> {
    let amount = f64::from_stack(state, 1)?;
    let mut sim = borrow_state_mut(state)?;
    if editor_mode_is(&sim, MODE_BASIC) && decor_is_selected(&sim) {
        sim.housing.editing_input.decor_angle += (amount * ROTATION_STEP).to_radians();
    }
    Ok(0)
}

fn rotate_exterior(state: &mut LuaState) -> LuaResult<u32> {
    let amount = f64::from_stack(state, 1)?;
    let mut sim = borrow_state_mut(state)?;
    if editor_mode_is(&sim, MODE_BASIC) && exterior_is_selected(&sim) {
        sim.housing.editing_input.exterior_angle += (amount * ROTATION_STEP).to_radians();
    }
    Ok(0)
}

/// INFERRED: a save keeps the new angle; the selection stays.
fn commit_decor(state: &mut LuaState) -> LuaResult<u32> {
    let mut sim = borrow_state_mut(state)?;
    let Some(guid) = sim.housing.placed_decor.selected.clone() else {
        return Ok(0);
    };
    let input = &mut sim.housing.editing_input;
    let turned = std::mem::take(&mut input.decor_angle);
    if turned != 0.0 {
        *input.saved_decor_angles.entry(guid).or_default() += turned;
    }
    Ok(0)
}

fn commit_exterior(state: &mut LuaState) -> LuaResult<u32> {
    let mut sim = borrow_state_mut(state)?;
    let input = &mut sim.housing.editing_input;
    input.saved_exterior_angle += std::mem::take(&mut input.exterior_angle);
    Ok(0)
}

fn next_axis(state: &mut LuaState) -> LuaResult<u32> {
    let mut sim = borrow_state_mut(state)?;
    let rotates = sim.housing.precision.active() == Some(ROTATE_SUBMODE);
    let has_target = decor_is_selected(&sim) || exterior_is_selected(&sim);
    if editor_mode_is(&sim, MODE_EXPERT) && rotates && has_target {
        sim.housing.editing_input.select_next_axis();
    }
    Ok(0)
}

fn hold_increment(state: &mut LuaState) -> LuaResult<u32> {
    let increment = u32::from_stack(state, 1)?;
    let active = bool::from_stack(state, 2)?;
    let mut sim = borrow_state_mut(state)?;
    let scales_exterior = increment & SCALE_INCREMENTS != 0 && exterior_is_selected(&sim);
    if increment & !INCREMENT_TYPES == 0 && !scales_exterior {
        sim.housing.editing_input.hold_increment(increment, active);
    }
    Ok(0)
}

fn confirm_stairs(state: &mut LuaState) -> LuaResult<u32> {
    let choice = Option::<i32>::from_stack(state, 1)?;
    if !editor_mode_is(&*borrow_state(state)?, MODE_LAYOUT) {
        return Ok(0);
    }
    if let Some(choice) = choice {
        let mut sim = borrow_state_mut(state)?;
        let housing = &mut sim.housing;
        if let Some((room_guid, door, floorplan)) = housing.layout.stair_target() {
            let up = choice == STAIR_UP;
            let request = LayoutRequest::PlaceStairs {
                room_guid,
                door,
                floorplan,
                up,
            };
            housing.editing_input.layout_requests.push(request);
        }
    }
    super::layout::clear_selections(state)?;
    Ok(0)
}

fn move_dragged_room(state: &mut LuaState) -> LuaResult<u32> {
    let request = LayoutRequest::MoveDraggedRoom {
        source_door: i32::from_stack(state, 1)?,
        room_guid: String::from_stack(state, 2)?,
        door: i32::from_stack(state, 3)?,
    };
    let mut sim = borrow_state_mut(state)?;
    if sim.housing.layout.is_dragging() {
        sim.housing.editing_input.layout_requests.push(request);
    }
    Ok(0)
}

fn rotate_focused_room(state: &mut LuaState) -> LuaResult<u32> {
    let left = bool::from_stack(state, 1)?;
    let mut sim = borrow_state_mut(state)?;
    let layout = &sim.housing.layout;
    let room_guid = layout.selected_room();
    if layout.is_dragging() || room_guid.is_some() {
        let request = LayoutRequest::RotateRoom { room_guid, left };
        sim.housing.editing_input.layout_requests.push(request);
    }
    Ok(0)
}

fn move_camera(state: &mut LuaState) -> LuaResult<u32> {
    let direction = u32::from_stack(state, 1)?;
    let pressed = bool::from_stack(state, 2)?;
    let mut sim = borrow_state_mut(state)?;
    if editor_mode_is(&sim, MODE_LAYOUT) && direction & !CAMERA_DIRECTIONS == 0 {
        let held = &mut sim.housing.editing_input.camera_directions;
        *held = with_bits(*held, direction, pressed);
    }
    Ok(0)
}

fn zoom_camera(state: &mut LuaState) -> LuaResult<u32> {
    let zoom_in = bool::from_stack(state, 1)?;
    let changed = {
        let mut sim = borrow_state_mut(state)?;
        editor_mode_is(&sim, MODE_LAYOUT) && sim.housing.editing_input.zoom(zoom_in)
    };
    state.push(Val::Bool(changed));
    Ok(1)
}

/// VERIFIED (clean-room answer 579): the argument is required and each value but nil and false
/// limits the reset to the active submode. The model has unsaved movement only for the rotation.
fn reset_precision(state: &mut LuaState) -> LuaResult<u32> {
    let active_only = match stack_val(state, 1) {
        Val::Nil => {
            let function = "ResetPrecisionChanges";
            return Err(bad_argument(1, function, "boolean expected, got nil"));
        }
        value => value != Val::Bool(false),
    };
    let mut sim = borrow_state_mut(state)?;
    let resets_rotation = !active_only || sim.housing.precision.active() == Some(ROTATE_SUBMODE);
    if editor_mode_is(&sim, MODE_EXPERT) && decor_is_selected(&sim) && resets_rotation {
        sim.housing.editing_input.decor_angle = 0.0;
    }
    Ok(0)
}

/// VERIFIED (clean-room answer 579): the selection ends, and its event comes inside the call.
fn cancel_exterior(state: &mut LuaState) -> LuaResult<u32> {
    let point = {
        let mut sim = borrow_state_mut(state)?;
        if !editor_mode_is(&sim, EXTERIOR_CUSTOMIZATION_MODE) {
            return Ok(0);
        }
        sim.housing.exterior.selected_fixture_point.take()
    };
    if point.is_some() {
        let selected = [Val::Bool(false)];
        dispatch_event_now(state, "HOUSING_FIXTURE_POINT_SELECTION_CHANGED", &selected)?;
    }
    Ok(0)
}
