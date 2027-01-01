pub mod pitch;
use std::collections::HashMap;

#[derive(Debug, Clone)]
pub struct VehicleSeat {
    /// Native control type string: "None", "Root" or "Child".
    pub control_type: String,
    /// Another occupant's (name, server); the player's seat is `VehicleSeatState::player_seat`.
    pub occupant: Option<(String, String)>,
    pub ejectable: bool,
    pub can_switch: bool,
    pub next_seat: Option<usize>,
    pub previous_seat: Option<usize>,
}

#[derive(Debug, Clone)]
pub struct VehicleIndicator {
    pub background: u32,
    /// (virtual seat index, x, y) per indicator seat, in display order.
    pub seats: Vec<(u32, f64, f64)>,
}

/// Supplied Vehicle row and current pitch of an aimable vehicle.
#[derive(Debug, Clone, Copy)]
pub struct VehiclePitch {
    pub radians: f64,
    pub vehicle_flags: u32,
    pub row_minimum_radians: f64,
    pub row_maximum_radians: f64,
    pub radians_per_second: f64,
}

#[derive(Debug, Default)]
pub struct VehicleSeatState {
    pub indicators: HashMap<u32, VehicleIndicator>,
    pub seats: Vec<VehicleSeat>,
    /// 1-based virtual seat the player occupies while in a vehicle.
    pub player_seat: Option<usize>,
    pub hides_pet_frame: bool,
    pub has_combo_points: bool,
    pub pitch: Option<VehiclePitch>,
    /// The held aim inputs. They belong to the player, so they change outside a vehicle too.
    pub aim_up_held: bool,
    pub aim_down_held: bool,
}

impl VehicleSeatState {
    /// Leaving clears seats and the player's seat; indicator layouts are host catalog data.
    pub fn leave_vehicle(&mut self) {
        self.seats.clear();
        self.player_seat = None;
        self.hides_pet_frame = false;
        self.has_combo_points = false;
        self.pitch = None;
    }
}
