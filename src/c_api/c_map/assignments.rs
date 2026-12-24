//! World regions of the maps, from the `UiMapAssignment` rows of the client. Region axes
//! follow the existing Retail world-position projection: world X decreases with map Y,
//! Y with map X (INFERRED, R88h110).
use std::collections::BTreeMap;
use std::sync::OnceLock;

use super::map_rects::map_link;
use crate::lua_api::SimState;
use crate::lua_api::state::MapRect;

type Point = (f64, f64);

pub(super) struct Assignment {
    pub(super) ui_map: i32,
    /// `OrderIndex`; 0 on Retail and PTR, where the generated rows do not have it.
    pub(super) order_index: i32,
    pub(super) continent: i32,
    /// `AreaTable` ID; 0 for a map of the whole world map.
    pub(super) area: i32,
    pub(super) ui_min: Point,
    pub(super) ui_max: Point,
    pub(super) region_min: Point,
    pub(super) region_max: Point,
}

#[cfg(client_ui_map_table)]
fn client_rows() -> impl Iterator<Item = Assignment> {
    use crate::client_map_tables as tables;
    tables::rows(tables::UI_MAP_ASSIGNMENT).map(|row| {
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
    })
}

/// Retail and PTR have their rows as generated source.
#[cfg(not(client_ui_map_table))]
fn client_rows() -> impl Iterator<Item = Assignment> {
    let point = |[x, y]: [f32; 2]| (f64::from(x), f64::from(y));
    sim_data_profile::ui_map_assignments::UI_MAP_ASSIGNMENTS
        .iter()
        .flat_map(|(ui_map, rows)| rows.iter().map(move |row| (*ui_map as i32, row)))
        .map(move |(ui_map, row)| Assignment {
            ui_map,
            order_index: 0,
            continent: row.map_id,
            area: row.area_id as i32,
            ui_min: point(row.ui_min),
            ui_max: point(row.ui_max),
            region_min: point(row.region_min),
            region_max: point(row.region_max),
        })
}

struct AssignmentTable {
    /// In file order; on Retail and PTR by UI map, then in file order.
    rows: Vec<Assignment>,
    /// Row indexes of each UI map, in file order.
    by_map: BTreeMap<i32, Vec<usize>>,
}

fn table() -> &'static AssignmentTable {
    static TABLE: OnceLock<AssignmentTable> = OnceLock::new();
    TABLE.get_or_init(|| {
        let rows: Vec<Assignment> = client_rows().collect();
        let mut by_map: BTreeMap<i32, Vec<usize>> = BTreeMap::new();
        for (index, row) in rows.iter().enumerate() {
            by_map.entry(row.ui_map).or_default().push(index);
        }
        AssignmentTable { rows, by_map }
    })
}

pub(super) fn assignments() -> &'static [Assignment] {
    &table().rows
}

/// The rows of one UI map, in file order.
pub(super) fn rows_of(ui_map: i32) -> impl Iterator<Item = &'static Assignment> {
    let table = table();
    let indexes = table.by_map.get(&ui_map).into_iter().flatten();
    indexes.map(move |&index| &table.rows[index])
}

#[cfg(feature = "client-wowforever")]
pub(crate) fn first_assigned_world_map_id(ui_map_id: i32) -> Option<i32> {
    rows_of(ui_map_id).next().map(|row| row.continent)
}

pub(super) fn ratio(value: f64, start: f64, end: f64) -> f64 {
    (value - start) / (end - start)
}

pub(super) fn interpolate(start: f64, end: f64, fraction: f64) -> f64 {
    start + (end - start) * fraction
}

impl Assignment {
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
/// INFERRED for the others). The native row order is UNKNOWN; this is the file order.
///
/// A `UiMapLink` row can replace this rectangle. Forever has no such row; the tables of
/// the other clients are not used here.
pub(super) fn rect_on_parent(sim: &SimState, ui_map: i32) -> Option<MapRect> {
    let parent = map_link(sim, ui_map)?.parent;
    rows_of(ui_map).find_map(|child| rows_of(parent).find_map(|row| row.child_rect(child)))
}

/// The children of `parent` that have a rectangle on it, in map ID order.
pub(super) fn child_rects(sim: &SimState, parent: i32) -> Vec<(i32, MapRect)> {
    let is_child = |id: &i32| map_link(sim, *id).is_some_and(|link| link.parent == parent);
    let children = table().by_map.keys().copied().filter(is_child);
    children
        .filter_map(|id| Some((id, rect_on_parent(sim, id)?)))
        .collect()
}

#[cfg(feature = "client-wowforever")]
pub(super) fn assignment_sizes(ui_map: i32) -> impl Iterator<Item = Point> {
    rows_of(ui_map).map(|row| {
        let ui_span = (row.ui_max.0 - row.ui_min.0, row.ui_max.1 - row.ui_min.1);
        let world_span = (
            row.region_max.0 - row.region_min.0,
            row.region_max.1 - row.region_min.1,
        );
        super::world_size::calculate_size(ui_span, world_span)
    })
}
