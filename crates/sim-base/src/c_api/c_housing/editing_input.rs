use crate::lua_api::state::HousingState;
use std::collections::BTreeMap;
const ROTATION_AXES: [u32; 3] = [1, 2, 4];
const ZOOM_STEP: f64 = 5.0;
const NEAREST_ZOOM: f64 = 30.0;
const FARTHEST_ZOOM: f64 = 120.0;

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
    pub fn select_next_axis(&mut self) {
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
    pub fn hold_increment(&mut self, increment: u32, active: bool) {
        let held = with_bits(self.held_increments, increment, active);
        if held == self.held_increments {
            return;
        }
        self.held_increments = held;
        if held == 0 {
            self.rotation_axis = None;
        }
    }

    pub fn zoom(&mut self, zoom_in: bool) -> bool {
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
    pub fn drop_decor_changes(&mut self) {
        self.editing_input.drop_decor_movement();
        self.preview_dyes.clear();
    }
}

pub fn with_bits(mask: u32, bits: u32, active: bool) -> u32 {
    if active { mask | bits } else { mask & !bits }
}
