//! INFERRED (R88h110): project the player's map-local position through the
//! 70707 UiMapAssignment rectangles. Region axes follow the existing Retail
//! world-position projection: world X decreases with map Y, Y with map X.
use std::sync::OnceLock;

use crate::lua_api::SimState;

type Point = (f64, f64);
#[derive(Clone, Copy, Debug)]
pub struct PlayerWorldPosition {
    pub ui_map: i32,
    pub continent: i32,
    pub world: Point,
}

struct Assignment {
    ui_map: i32,
    continent: i32,
    ui_min: Point,
    ui_max: Point,
    region_min: Point,
    region_max: Point,
}

fn parse_assignment(line: &str) -> Assignment {
    // Build-specific Wago export; column order is recorded in the CSV header.
    let columns: Vec<_> = line.split(',').collect();
    let coordinate = |index: usize| {
        columns[index]
            .parse::<f64>()
            .expect("UiMapAssignment coordinate")
    };
    Assignment {
        ui_map: columns[11].parse().expect("UiMapAssignment UiMapID"),
        continent: columns[13].parse().expect("UiMapAssignment MapID"),
        ui_min: (coordinate(0), coordinate(1)),
        ui_max: (coordinate(2), coordinate(3)),
        region_min: (coordinate(4), coordinate(5)),
        region_max: (coordinate(7), coordinate(8)),
    }
}

fn assignments() -> &'static [Assignment] {
    static ROWS: OnceLock<Vec<Assignment>> = OnceLock::new();
    ROWS.get_or_init(|| {
        include_str!("../../../data/db2/wowforever-1.60.1.70707/UiMapAssignment.csv")
            .lines()
            .skip(1)
            .map(parse_assignment)
            .collect()
    })
}

pub(crate) fn first_assigned_world_map_id(ui_map_id: i32) -> Option<i32> {
    assignments()
        .iter()
        .find(|row| row.ui_map == ui_map_id)
        .map(|row| row.continent)
}

fn fraction(value: f64, start: f64, end: f64) -> Option<f64> {
    let fraction = (value - start) / (end - start);
    (0.0..=1.0).contains(&fraction).then_some(fraction)
}

fn interpolate(start: f64, end: f64, fraction: f64) -> f64 {
    start + (end - start) * fraction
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

    fn project(&self, position: PlayerWorldPosition) -> Option<Point> {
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

fn is_ancestor(sim: &SimState, mut child: i32, ancestor: i32) -> bool {
    // Bound traversal by the catalog size so a malformed cycle terminates.
    for _ in 0..sim.maps.len() {
        if child == ancestor {
            return true;
        }
        let Some(map) = sim.maps.get(&child) else {
            return false;
        };
        child = map.parent_map_id;
    }
    false
}

impl PlayerWorldPosition {
    pub fn from_map_position(ui_map: i32, normalized: Point) -> Option<Self> {
        assignments()
            .iter()
            .filter(|row| row.ui_map == ui_map)
            .find_map(|row| row.unproject(normalized))
    }
}

pub(super) fn player_position_on_map(sim: &SimState, target_map: i32) -> Option<Point> {
    let position = sim.player_world_position;
    if !is_ancestor(sim, position.ui_map, target_map)
        && !is_ancestor(sim, target_map, position.ui_map)
    {
        return None;
    }
    assignments()
        .iter()
        .filter(|row| row.ui_map == target_map)
        .find_map(|row| row.project(position))
}

pub(super) fn assignment_sizes(ui_map: i32) -> impl Iterator<Item = Point> {
    assignments()
        .iter()
        .filter(move |row| row.ui_map == ui_map)
        .map(|row| {
            let ui_span = (row.ui_max.0 - row.ui_min.0, row.ui_max.1 - row.ui_min.1);
            let world_span = (
                row.region_max.0 - row.region_min.0,
                row.region_max.1 - row.region_min.1,
            );
            super::world_size::calculate_size(ui_span, world_span)
        })
}
