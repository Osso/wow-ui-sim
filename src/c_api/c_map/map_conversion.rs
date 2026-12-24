//! Conversion of a position on one map to another map, through the computed rectangles of
//! the maps in their parents.
//!
//! VERIFIED for Mists and Retail by static analysis (clean-room answer 155); INFERRED for
//! the other clients.
//!
//! Gap: a `UiMapLink` row natively makes a computed rectangle unusable; that table is not
//! used here. Wrath has no computed rectangles, so its maps have no conversion.
use super::assignment_choice::{Point, single};
use super::map_rects::{MapLink, map_link};
use super::rect_source::rect_on_parent;
use super::world_position::blend;
use crate::client_profile::ACTIVE;
use crate::lua_api::SimState;

/// `UIMapType` Cosmic, World, Dungeon and Micro: the way up does not go to them.
const TYPES_WITHOUT_ASCENT: [i32; 4] = [0, 1, 4, 5];
/// `UiMap.Flags` bit 9: the way up does not go to the map.
const NO_ASCENT_FLAG: i32 = 1 << 9;
/// `UiMap.Flags` bit 7: no map has a computed rectangle on it.
const NO_COMPUTED_RECT_FLAG: i32 = 1 << 7;
/// `UiMap.Flags` bit 21: a child of the map has the position of the map itself on the
/// parent of the map. Only Retail and PTR have the rule.
const POSITION_OF_PARENT_FLAG: i32 = 1 << 21;

/// Upper left and lower right corner of a map in its parent.
type Corners = (Point, Point);

/// The point of `from` on `to`: up to the first map that has both, then down. `None` when
/// a map on the way has no computed rectangle.
pub(super) fn position_on_map(sim: &SimState, from: i32, to: i32, point: Point) -> Option<Point> {
    if let Some(up) = rects_below(sim, from, to) {
        return Some(up.into_iter().fold(point, point_on_parent));
    }
    let (up, down) = climb(sim, from, to)?;
    let point = up.into_iter().fold(point, point_on_parent);
    Some(down.into_iter().rev().fold(point, point_on_child))
}

/// The rectangles from `from` up to the first map over `to`, and those from `to` up to it.
fn climb(sim: &SimState, from: i32, to: i32) -> Option<(Vec<Corners>, Vec<Corners>)> {
    let mut rects = Vec::new();
    let mut current = from;
    // The catalog size bounds the walk, so a cycle ends.
    for _ in 0..=sim.maps.len() {
        if let Some(down) = rects_below(sim, to, current) {
            return Some((rects, down));
        }
        rects.push(computed_rect(sim, current)?);
        current = map_link(sim, current)?.parent;
        if !allows_ascent(map_link(sim, current)?) {
            return None;
        }
    }
    None
}

fn allows_ascent(map: MapLink) -> bool {
    !TYPES_WITHOUT_ASCENT.contains(&map.map_type) && map.flags & NO_ASCENT_FLAG == 0
}

/// The rectangles from `map` up to `top_map`; `None` when `top_map` is not over `map`.
fn rects_below(sim: &SimState, map: i32, top_map: i32) -> Option<Vec<Corners>> {
    let mut rects = Vec::new();
    let mut current = map;
    for _ in 0..=sim.maps.len() {
        if current == top_map {
            return Some(rects);
        }
        let rect = computed_rect(sim, current)?;
        current = map_link(sim, current)?.parent;
        if !gives_own_position(map_link(sim, current)?, top_map) {
            rects.push(rect);
        }
    }
    None
}

fn gives_own_position(map: MapLink, top_map: i32) -> bool {
    ACTIVE.uses_retail_model() && map.flags & POSITION_OF_PARENT_FLAG != 0 && map.parent == top_map
}

fn computed_rect(sim: &SimState, ui_map: i32) -> Option<Corners> {
    let parent = map_link(sim, map_link(sim, ui_map)?.parent)?;
    if parent.flags & NO_COMPUTED_RECT_FLAG != 0 {
        return None;
    }
    let rect = rect_on_parent(sim, ui_map)?;
    let (min, max) = (
        single((rect.left, rect.top)),
        single((rect.right, rect.bottom)),
    );
    let has_area = max.0 - min.0 > f32::EPSILON && max.1 - min.1 > f32::EPSILON;
    has_area.then_some((min, max))
}

fn point_on_parent((x, y): Point, (min, max): Corners) -> Point {
    (blend(min.0, max.0, x), blend(min.1, max.1, y))
}

fn point_on_child((x, y): Point, (min, max): Corners) -> Point {
    ((x - min.0) / (max.0 - min.0), (y - min.1) / (max.1 - min.1))
}

#[cfg(all(test, not(feature = "client-wrath")))]
#[path = "map_conversion_tests.rs"]
mod tests;
