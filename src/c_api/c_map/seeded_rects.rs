//! Child map rects of the clients without their own map tables: supplied through
//! `MapData.child_rects` and `MapData.rect_on_parent`.

use crate::lua_api::SimState;
use crate::lua_api::state::MapRect;

const MAP_RECT_MAX_DEPTH: usize = 16;

/// The first supplied child rect that contains the point.
pub(super) fn child_map_at(sim: &SimState, parent_map: i32, (x, y): (f64, f64)) -> Option<i32> {
    sim.maps
        .get(&parent_map)?
        .child_rects
        .iter()
        .find(|rect| x >= rect.left && x <= rect.right && y >= rect.top && y <= rect.bottom)
        .map(|rect| rect.map_id)
}

/// Walk parent links from `ui_map_id` up to `top_map_id`, composing
/// each `rect_on_parent` so the returned rect describes `ui_map_id`'s
/// footprint inside `top_map_id`'s coordinate space. Identity rect is
/// returned when `ui_map_id == top_map_id`. Returns `None` when the
/// chain misses `top_map_id`, exceeds `MAP_RECT_MAX_DEPTH`, or hits a
/// link without a seeded `rect_on_parent`.
pub(super) fn map_rect_on_map(sim: &SimState, ui_map_id: i32, top_map_id: i32) -> Option<MapRect> {
    let mut rect = MapRect {
        left: 0.0,
        right: 1.0,
        top: 0.0,
        bottom: 1.0,
    };
    let mut current = ui_map_id;
    for _ in 0..MAP_RECT_MAX_DEPTH {
        if current == top_map_id {
            return Some(rect);
        }
        let map = sim.maps.get(&current)?;
        let parent_rect = map.rect_on_parent?;
        rect = compose_rect_in_parent(parent_rect, rect);
        current = map.parent_map_id;
    }
    None
}

/// Project an inner rect (in `current`'s normalized space) into the
/// parent's normalized space, given the placement of `current` inside
/// the parent (`parent_rect`).
fn compose_rect_in_parent(parent_rect: MapRect, inner: MapRect) -> MapRect {
    let span_x = parent_rect.right - parent_rect.left;
    let span_y = parent_rect.bottom - parent_rect.top;
    MapRect {
        left: parent_rect.left + inner.left * span_x,
        right: parent_rect.left + inner.right * span_x,
        top: parent_rect.top + inner.top * span_y,
        bottom: parent_rect.top + inner.bottom * span_y,
    }
}
