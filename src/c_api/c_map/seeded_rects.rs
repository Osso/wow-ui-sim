//! Child map rects of Wrath, which has no map tables here: supplied through
//! `MapData.child_rects` and `MapData.rect_on_parent`.

use crate::lua_api::SimState;
use crate::lua_api::state::MapRect;

pub(super) fn rect_on_parent(sim: &SimState, ui_map: i32) -> Option<MapRect> {
    sim.maps.get(&ui_map)?.rect_on_parent
}

pub(super) fn child_rects(sim: &SimState, parent: i32) -> Vec<(i32, MapRect)> {
    let rect = |child: &crate::lua_api::state::MapChildRect| MapRect {
        left: child.left,
        right: child.right,
        top: child.top,
        bottom: child.bottom,
    };
    let children = sim.maps.get(&parent).map(|map| &map.child_rects);
    children
        .into_iter()
        .flatten()
        .map(|child| (child.map_id, rect(child)))
        .collect()
}
