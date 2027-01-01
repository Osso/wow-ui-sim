//! Child map rectangles from the world regions of `UiMapAssignment`, for all clients
//! except Wrath.
use super::assignments::rows_of;
use super::assignments::table;
use super::map_rects::map_link;
use crate::lua_api::SimState;
use crate::lua_api::state::MapRect;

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
