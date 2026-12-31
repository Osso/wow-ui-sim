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
use crate::lua_api::state::HousingState;
use crate::lua_bridge::{FromStack, stack_val, table_set_rust_fn_static};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, RustFn, Val};
use std::collections::BTreeMap;

/// Degrees for an amount of one.
const ROTATION_STEP: f64 = 15.0;
/// `Enum.HousingPrecisionSubmode.Rotate`.
const ROTATE_SUBMODE: i32 = 1;
const ROTATION_AXES: [u32; 3] = [1, 2, 4];
/// All values of `Enum.HousingIncrementType`, and the two of the scale.
const INCREMENT_TYPES: u32 = 0x3ff;
const SCALE_INCREMENTS: u32 = 256 | 512;
/// All values of `Enum.HousingLayoutCameraDirection`.
const CAMERA_DIRECTIONS: u32 = 0xf;
const ZOOM_STEP: f64 = 5.0;
const NEAREST_ZOOM: f64 = 30.0;
const FARTHEST_ZOOM: f64 = 120.0;
/// `Enum.HousingLayoutStairDirection.Up`.
const STAIR_UP: i32 = 0;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LayoutRequest {
    PlaceStairs {
        room_guid: String,
        door: i32,
        floorplan: i32,
        up: bool,
    },
    MoveDraggedRoom {
        source_door: i32,
        room_guid: String,
        door: i32,
    },
    /// The room is `None` while the player drags one.
    RotateRoom {
        room_guid: Option<String>,
        left: bool,
    },
    RemoveRoom(String),
}

#[derive(Clone, Debug)]
pub struct EditingInput {
    /// Radians that the selected decor turned since the last save.
    pub decor_angle: f64,
    /// Saved radians for each decor GUID.
    pub saved_decor_angles: BTreeMap<String, f64>,
    pub exterior_angle: f64,
    pub saved_exterior_angle: f64,
    /// One of the flags 1, 2 and 4: X, Y and Z.
    pub rotation_axis: Option<u32>,
    /// Mask of `Enum.HousingIncrementType`; the host applies the held types each frame.
    pub held_increments: u32,
    /// Mask of `Enum.HousingLayoutCameraDirection`.
    pub camera_directions: u32,
    /// UNKNOWN: the first distance; the simulator starts at the farthest one.
    pub camera_distance: f64,
    /// The player drags the view of the layout, not a room.
    pub view_dragged: bool,
    pub layout_requests: Vec<LayoutRequest>,
}

impl Default for EditingInput {
    fn default() -> Self {
        Self {
            decor_angle: 0.0,
            saved_decor_angles: BTreeMap::new(),
            exterior_angle: 0.0,
            saved_exterior_angle: 0.0,
            rotation_axis: None,
            held_increments: 0,
            camera_directions: 0,
            camera_distance: FARTHEST_ZOOM,
            view_dragged: false,
            layout_requests: Vec::new(),
        }
    }
}

impl EditingInput {
    /// The next axis after the selected one, or the first one.
    fn select_next_axis(&mut self) {
        let next = match self.rotation_axis {
            Some(axis) => axis << 1,
            None => ROTATION_AXES[0],
        };
        self.rotation_axis = Some(if ROTATION_AXES.contains(&next) {
            next
        } else {
            ROTATION_AXES[0]
        });
    }

    /// The release of the last held type resets the axes.
    fn hold_increment(&mut self, increment: u32, active: bool) {
        let held = with_bits(self.held_increments, increment, active);
        if held == self.held_increments {
            return;
        }
        self.held_increments = held;
        if held == 0 {
            self.rotation_axis = None;
        }
    }

    fn zoom(&mut self, zoom_in: bool) -> bool {
        let step = if zoom_in { -ZOOM_STEP } else { ZOOM_STEP };
        let distance = (self.camera_distance + step).clamp(NEAREST_ZOOM, FARTHEST_ZOOM);
        let changed = distance != self.camera_distance;
        self.camera_distance = distance;
        changed
    }

    /// Forget the movement of a decor that is no longer selected.
    fn drop_decor_movement(&mut self) {
        self.decor_angle = 0.0;
        self.rotation_axis = None;
        self.held_increments = 0;
    }
}

impl HousingState {
    /// INFERRED: unsaved changes belong to the selected decor and end with its selection.
    pub(super) fn drop_decor_changes(&mut self) {
        self.editing_input.drop_decor_movement();
        self.preview_dyes.clear();
    }
}

fn with_bits(mask: u32, bits: u32, active: bool) -> u32 {
    if active { mask | bits } else { mask & !bits }
}

pub(super) fn register(state: &mut LuaState) -> LuaResult<()> {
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
