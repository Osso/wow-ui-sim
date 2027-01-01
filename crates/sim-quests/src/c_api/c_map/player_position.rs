use super::assignments::rows_of;
use crate::lua_api::SimState;
pub use sim_base::c_api::c_map::player_position::PlayerWorldPosition;
use sim_base::c_api::c_map::player_position::Point;

fn is_ancestor(sim: &SimState, mut child: i32, ancestor: i32) -> bool {
    // Bound traversal by the catalog size so a malformed cycle terminates.
    for _ in 0..sim.maps.len() {
        if child == ancestor {
            return true;
        }
        let Some(map) = sim.maps.get(&child) else {
            return false;
        };
        child = map.parent_map_id;
    }
    false
}

pub(super) fn player_position_on_map(sim: &SimState, target_map: i32) -> Option<Point> {
    let position = sim.player_world_position;
    if !is_ancestor(sim, position.ui_map, target_map)
        && !is_ancestor(sim, target_map, position.ui_map)
    {
        return None;
    }
    rows_of(target_map).find_map(|row| row.project(position))
}
