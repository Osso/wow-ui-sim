//! Child map rectangles from the world regions of `UiMapAssignment`, for all clients
//! except Wrath.
use super::assignments::{Assignment, Point, rows_of, table};
use super::map_rects::map_link;
use crate::lua_api::SimState;
use crate::lua_api::state::MapRect;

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
