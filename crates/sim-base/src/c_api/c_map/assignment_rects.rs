//! Child map rectangles from the world regions of `UiMapAssignment`, for all clients
//! except Wrath.
use super::assignments::Assignment;
use super::assignments::Point;
use crate::lua_api::state::MapRect;

pub(super) fn ratio(value: f64, start: f64, end: f64) -> f64 {
    (value - start) / (end - start)
}

pub(super) fn interpolate(start: f64, end: f64, fraction: f64) -> f64 {
    start + (end - start) * fraction
}

impl Assignment {
    /// Where `child`'s world region is on this map; it can reach outside 0..1.
    pub fn child_rect(&self, child: &Assignment) -> Option<MapRect> {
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
