//! INFERRED (R88h110): project the player's map-local position through the
//! client's UiMapAssignment rectangles. Region axes follow the existing Retail
//! world-position projection: world X decreases with map Y, Y with map X.
use std::sync::OnceLock;

use crate::client_map_tables as tables;
use crate::lua_api::SimState;
use crate::lua_api::state::{MapData, MapRect};

type Point = (f64, f64);
#[derive(Clone, Copy, Debug)]
pub struct PlayerWorldPosition {
    pub ui_map: i32,
    pub continent: i32,
    pub world: Point,
}

pub(super) struct Assignment {
    pub(super) ui_map: i32,
    pub(super) order_index: i32,
    pub(super) continent: i32,
    /// `AreaTable` ID; 0 for a map of the whole world map.
    pub(super) area: i32,
    pub(super) ui_min: Point,
    pub(super) ui_max: Point,
    pub(super) region_min: Point,
    pub(super) region_max: Point,
}

fn parse_assignment(row: Vec<&str>) -> Assignment {
    let coordinate = |column| tables::number::<f64>(&row, column);
    Assignment {
        ui_map: tables::number(&row, 11),
        order_index: tables::number(&row, 12),
        continent: tables::number(&row, 13),
        area: tables::number(&row, 14),
        ui_min: (coordinate(0), coordinate(1)),
        ui_max: (coordinate(2), coordinate(3)),
        region_min: (coordinate(4), coordinate(5)),
        region_max: (coordinate(7), coordinate(8)),
    }
}

pub(super) fn assignments() -> &'static [Assignment] {
    static ROWS: OnceLock<Vec<Assignment>> = OnceLock::new();
    ROWS.get_or_init(|| {
        tables::rows(tables::UI_MAP_ASSIGNMENT)
            .map(parse_assignment)
            .collect()
    })
}

#[cfg(feature = "client-wowforever")]
pub(crate) fn first_assigned_world_map_id(ui_map_id: i32) -> Option<i32> {
    assignments()
        .iter()
        .find(|row| row.ui_map == ui_map_id)
        .map(|row| row.continent)
}

fn ratio(value: f64, start: f64, end: f64) -> f64 {
    (value - start) / (end - start)
}

fn fraction(value: f64, start: f64, end: f64) -> Option<f64> {
    let fraction = ratio(value, start, end);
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

    /// Where `child`'s world region is on this map; it can reach outside 0..1.
    fn child_rect(&self, child: &Assignment) -> Option<MapRect> {
        let same_world = self.continent >= 0 && self.continent == child.continent;
        if !(same_world && self.has_world_span() && child.has_world_span()) {
            return None;
        }
        let (left, top) = self.map_point(child.region_max);
        let (right, bottom) = self.map_point(child.region_min);
        Some(MapRect {
            left,
            right,
            top,
            bottom,
        })
    }

    fn has_world_span(&self) -> bool {
        self.region_max.0 > self.region_min.0 && self.region_max.1 > self.region_min.1
    }

    fn map_point(&self, (world_x, world_y): Point) -> Point {
        let u = ratio(world_y, self.region_max.1, self.region_min.1);
        let v = ratio(world_x, self.region_max.0, self.region_min.0);
        (
            interpolate(self.ui_min.0, self.ui_max.0, u),
            interpolate(self.ui_min.1, self.ui_max.1, v),
        )
    }
}

/// The rectangle of a map in its parent: the first pair of a child row and a parent
/// row of the same world, child rows in the outer loop (VERIFIED for Forever and Mists,
/// INFERRED for Era). The native row order is UNKNOWN; this is the file order.
///
/// A `UiMapLink` row can replace this rectangle. Forever has no such row; the table of
/// Era is not available.
pub(super) fn rect_on_parent(map: &MapData) -> Option<MapRect> {
    let rows_of = |id| assignments().iter().filter(move |row| row.ui_map == id);
    rows_of(map.ui_map_id)
        .find_map(|child| rows_of(map.parent_map_id).find_map(|parent| parent.child_rect(child)))
}

/// The children of `parent` that have a rectangle on it, in map ID order.
pub(super) fn child_rects(sim: &SimState, parent: &MapData) -> Vec<(i32, MapRect)> {
    parent
        .child_map_ids
        .iter()
        .filter_map(|id| Some((*id, rect_on_parent(sim.maps.get(id)?)?)))
        .collect()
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

#[cfg(feature = "client-wowforever")]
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
