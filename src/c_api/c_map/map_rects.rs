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

/// `UIMapType` Dungeon, Micro and Orphan: a point on the parent never selects them, and
/// a point on them never reads zone position data.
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

/// The map at a position of `queried_map`. Zone position data decides where the world
/// map has it, and rectangles elsewhere. `ignore_zone_data` skips the data, but gives no
/// return to the rectangles (VERIFIED: clean-room answer 138).
///
/// Gap: natively a rectangle from a `UiMapLink` row goes first; no client table here has one.
pub(super) fn map_at(
    sim: &SimState,
    queried_map: i32,
    point: (f64, f64),
    ignore_zone_data: bool,
) -> Option<&MapData> {
    let queried = sim.maps.get(&queried_map)?;
    #[cfg(client_map_tables)]
    if let Some(position) = zone_position(queried, point) {
        return if ignore_zone_data {
            None
        } else {
            position.map(sim)
        };
    }
    // The other clients have no zone position data here.
    #[cfg(not(client_map_tables))]
    let _ = ignore_zone_data;
    child_map_at(sim, queried, point)
}

#[cfg(client_map_tables)]
fn zone_position(
    queried: &MapData,
    point: (f64, f64),
) -> Option<super::zone_grid::ZonePosition<'_>> {
    if TYPES_WITHOUT_POSITION.contains(&queried.map_type) {
        return None;
    }
    super::zone_grid::ZonePosition::find(queried, point)
}

/// The child whose rectangle contains the point, edges included, and whose center is
/// nearest to it. The first one wins a tie.
fn child_map_at<'a>(sim: &'a SimState, parent: &MapData, point: (f64, f64)) -> Option<&'a MapData> {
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
