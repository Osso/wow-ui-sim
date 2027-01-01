//! Vehicle pitch from supplied Vehicle row observations and elapsed time.

use super::VehiclePitch;
use rilua::Val;
// VERIFIED (R88h229, Retail 70688): mask 64 of the Vehicle row selects row limits.
const USE_ROW_PITCH_LIMITS: u32 = 1 << 6;
const FIXED_PITCH_LIMIT: f64 = std::f32::consts::FRAC_PI_2 as f64;

impl VehiclePitch {
    pub fn limits(&self) -> (f64, f64) {
        if self.vehicle_flags & USE_ROW_PITCH_LIMITS != 0 {
            (self.row_minimum_radians, self.row_maximum_radians)
        } else {
            (-FIXED_PITCH_LIMIT, FIXED_PITCH_LIMIT)
        }
    }

    pub fn offset(&mut self, signed_radians: f64) -> Option<[Val; 2]> {
        let (minimum, maximum) = self.limits();
        let next = (self.radians + signed_radians).clamp(minimum, maximum);
        if next == self.radians {
            return None;
        }
        self.radians = next;
        let normalized = (next - minimum) / (maximum - minimum);
        Some([Val::Num(normalized), Val::Num(next)])
    }
}
