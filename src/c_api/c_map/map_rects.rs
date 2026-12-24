//! Rules of `C_Map.GetMapRectOnMap` and `C_Map.GetMapInfoAtPosition`.
//!
//! VERIFIED for Forever, Mists and Retail by static analysis (clean-room answer 135);
//! INFERRED for the other clients. The rectangle of a map in its parent comes from
//! `rect_source`: world regions of the client tables, or supplied rectangles.

use super::rect_source;
use crate::lua_api::SimState;
use crate::lua_api::state::{MapData, MapRect};

const WHOLE_MAP: MapRect = MapRect {
    left: 0.0,
    right: 1.0,
    top: 0.0,
    bottom: 1.0,
};

/// `UIMapType` Dungeon, Micro and Orphan: a point on the parent never selects them.
const TYPES_WITHOUT_POSITION: std::ops::RangeInclusive<i32> = 4..=6;

/// Compose the rectangle through each parent up to `top_map`, without a cut at the
/// edges. `None` when `top_map` is not an ancestor or a map between has no rectangle.
pub(super) fn map_rect_on_map(sim: &SimState, map: i32, top_map: i32) -> Option<MapRect> {
    let mut rect = WHOLE_MAP;
    let mut current = map;
    // Bound traversal by the catalog size so a malformed cycle terminates.
    for _ in 0..=sim.maps.len() {
        if current == top_map {
            return Some(rect);
        }
        let data = sim.maps.get(&current)?;
        rect = place_in_parent(rect_source::rect_on_parent(data)?, rect);
        current = data.parent_map_id;
    }
    None
}

fn place_in_parent(parent: MapRect, inner: MapRect) -> MapRect {
    let x = |t: f64| (1.0 - t) * parent.left + t * parent.right;
    let y = |t: f64| (1.0 - t) * parent.top + t * parent.bottom;
    MapRect {
        left: x(inner.left),
        right: x(inner.right),
        top: y(inner.top),
        bottom: y(inner.bottom),
    }
}

/// The child whose rectangle contains the point, edges included, and whose center is
/// nearest to it. The first one wins a tie.
///
/// Gap: natively the zone position data of the client decides before a calculated
/// rectangle does. The simulator does not have that data.
pub(super) fn child_map_at(sim: &SimState, parent_map: i32, point: (f64, f64)) -> Option<&MapData> {
    let parent = sim.maps.get(&parent_map)?;
    rect_source::child_rects(sim, parent)
        .into_iter()
        .filter(|(_, rect)| contains(rect, point))
        .filter_map(|(id, rect)| Some((sim.maps.get(&id)?, center_distance(&rect, point))))
        .filter(|(map, _)| !TYPES_WITHOUT_POSITION.contains(&map.map_type))
        .min_by(|(_, a), (_, b)| a.total_cmp(b))
        .map(|(map, _)| map)
}

fn contains(rect: &MapRect, (x, y): (f64, f64)) -> bool {
    (rect.left..=rect.right).contains(&x) && (rect.top..=rect.bottom).contains(&y)
}

/// Squared distance from the point to the center of the rectangle.
fn center_distance(rect: &MapRect, (x, y): (f64, f64)) -> f64 {
    let dx = (rect.left + rect.right) / 2.0 - x;
    let dy = (rect.top + rect.bottom) / 2.0 - y;
    dx * dx + dy * dy
}
