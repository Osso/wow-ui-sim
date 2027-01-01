//! INFERRED (R88h110): project the player's map-local position through the
//! `UiMapAssignment` rectangles of the client.
use super::assignment_rects::{interpolate, ratio};
use super::assignments::{Assignment, rows_of};

pub type Point = (f64, f64);

#[derive(Clone, Copy, Debug)]
pub struct PlayerWorldPosition {
    pub ui_map: i32,
    pub continent: i32,
    pub world: Point,
}

fn fraction(value: f64, start: f64, end: f64) -> Option<f64> {
    let fraction = ratio(value, start, end);
    (0.0..=1.0).contains(&fraction).then_some(fraction)
}

impl Assignment {
    fn unproject(&self, (x, y): Point) -> Option<PlayerWorldPosition> {
        let u = fraction(x, self.ui_min.0, self.ui_max.0)?;
        let v = fraction(y, self.ui_min.1, self.ui_max.1)?;
        let world_x = interpolate(self.region_max.0, self.region_min.0, v);
        let world_y = interpolate(self.region_max.1, self.region_min.1, u);
        Some(PlayerWorldPosition {
            ui_map: self.ui_map,
            continent: self.continent,
            world: (world_x, world_y),
        })
    }

    pub fn project(&self, position: PlayerWorldPosition) -> Option<Point> {
        let (world_x, world_y) = position.world;
        if self.continent != position.continent {
            return None;
        }
        let u = fraction(world_y, self.region_max.1, self.region_min.1)?;
        let v = fraction(world_x, self.region_max.0, self.region_min.0)?;
        Some((
            interpolate(self.ui_min.0, self.ui_max.0, u),
            interpolate(self.ui_min.1, self.ui_max.1, v),
        ))
    }
}

impl PlayerWorldPosition {
    pub fn from_map_position(ui_map: i32, normalized: Point) -> Option<Self> {
        rows_of(ui_map).find_map(|row| row.unproject(normalized))
    }
}
