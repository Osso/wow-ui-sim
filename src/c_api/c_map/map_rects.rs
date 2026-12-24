//! Rules of `C_Map.GetMapRectOnMap` and `C_Map.GetMapInfoAtPosition`.
//!
//! VERIFIED for Forever, Mists and Retail by static analysis (clean-room answer 135);
//! INFERRED for the other clients. The rectangle of a map in its parent comes from
//! `rect_source`: world regions of the client tables, or supplied rectangles.

use super::rect_source;
use crate::lua_api::SimState;
use crate::lua_api::state::MapRect;

const WHOLE_MAP: MapRect = MapRect {
    left: 0.0,
    right: 1.0,
    top: 0.0,
    bottom: 1.0,
};

/// `UIMapType` Dungeon, Micro and Orphan: a point on the parent never selects them, and
/// a point on them never reads zone position data.
const TYPES_WITHOUT_POSITION: std::ops::RangeInclusive<i32> = 4..=6;

/// Place of a map in the hierarchy.
#[derive(Clone, Copy)]
pub(super) struct MapLink {
    pub(super) map_type: i32,
    pub(super) parent: i32,
    /// `UiMap.Flags`; 0 for the listed maps of Wrath.
    pub(super) flags: i32,
}

/// `SimState.maps` has only some maps of Retail and PTR; the `UiMap` table has all.
pub(super) fn map_link(sim: &SimState, ui_map: i32) -> Option<MapLink> {
    if let Some(map) = sim.maps.get(&ui_map) {
        return Some(MapLink {
            map_type: map.map_type,
            parent: map.parent_map_id,
            flags: map.flags,
        });
    }
    super::ui_map_table_entry(ui_map).map(|info| MapLink {
        map_type: info.map_type as i32,
        parent: info.parent_map_id as i32,
        flags: info.flags as i32,
    })
}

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
        rect = place_in_parent(rect_source::rect_on_parent(sim, current)?, rect);
        current = map_link(sim, current)?.parent;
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
/// Gap: natively a rectangle from a `UiMapLink` row goes first; that table is not used here.
pub(super) fn map_at(
    sim: &SimState,
    queried_map: i32,
    point: (f64, f64),
    ignore_zone_data: bool,
) -> Option<i32> {
    let queried = map_link(sim, queried_map)?;
    #[cfg(not(feature = "client-wrath"))]
    if let Some(position) = zone_position(queried_map, queried, point) {
        return if ignore_zone_data {
            None
        } else {
            position.map(sim)
        };
    }
    // Wrath has no zone position data here.
    #[cfg(feature = "client-wrath")]
    let _ = (queried, ignore_zone_data);
    child_map_at(sim, queried_map, point)
}

#[cfg(not(feature = "client-wrath"))]
fn zone_position(
    ui_map: i32,
    queried: MapLink,
    point: (f64, f64),
) -> Option<super::zone_grid::ZonePosition> {
    if TYPES_WITHOUT_POSITION.contains(&queried.map_type) {
        return None;
    }
    super::zone_grid::ZonePosition::find(ui_map, queried.parent, point)
}

/// The child whose rectangle contains the point, edges included, and whose center is
/// nearest to it. The first one wins a tie.
fn child_map_at(sim: &SimState, parent: i32, point: (f64, f64)) -> Option<i32> {
    rect_source::child_rects(sim, parent)
        .into_iter()
        .filter(|(_, rect)| contains(rect, point))
        .filter(|(id, _)| {
            map_link(sim, *id).is_some_and(|map| !TYPES_WITHOUT_POSITION.contains(&map.map_type))
        })
        .map(|(id, rect)| (id, center_distance(&rect, point)))
        .min_by(|(_, a), (_, b)| a.total_cmp(b))
        .map(|(id, _)| id)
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
