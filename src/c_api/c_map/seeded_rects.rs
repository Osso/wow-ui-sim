//! Child map rects of the clients without their own map tables: supplied through
//! `MapData.child_rects` and `MapData.rect_on_parent`.

use crate::lua_api::SimState;
use crate::lua_api::state::{MapData, MapRect};

pub(super) fn rect_on_parent(map: &MapData) -> Option<MapRect> {
    map.rect_on_parent
}

pub(super) fn child_rects(_sim: &SimState, parent: &MapData) -> Vec<(i32, MapRect)> {
    let rect = |child: &crate::lua_api::state::MapChildRect| MapRect {
        left: child.left,
        right: child.right,
        top: child.top,
        bottom: child.bottom,
    };
    parent
        .child_rects
        .iter()
        .map(|child| (child.map_id, rect(child)))
        .collect()
}
