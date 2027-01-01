//! Moves the player to a world position. See `docs/specs/classic-flight-master.md`.
use super::assignment_choice::Point;
use super::assignments::Assignment;
use super::zone_grid::area_row;
use crate::lua_api::SimState;

const WORLD_MAP_SYSTEM: i32 = 0;

/// A world position and the `AreaTable` ID of its ground.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WorldPlace {
    pub continent: i32,
    pub world: Point,
    pub area: i32,
}

/// Puts the player at the place. Gives the event of the change of zone or subzone.
pub(crate) fn move_player(sim: &mut SimState, place: &WorldPlace) -> Option<&'static str> {
    let area = crate::areas::place(place.area)?;
    if let Some(row) = area_row(
        sim,
        (place.continent, place.world),
        area.zone_id,
        WORLD_MAP_SYSTEM,
    ) {
        set_position(sim, row, place);
    }
    area.enter(&mut sim.world)
}

#[cfg(client_map_tables)]
fn set_position(sim: &mut SimState, row: &Assignment, place: &WorldPlace) {
    sim.player_world_position = super::PlayerWorldPosition {
        ui_map: row.ui_map,
        continent: place.continent,
        world: (place.world.0.into(), place.world.1.into()),
    };
    // It would override the map of the position.
    sim.quest_log_selected_map_id = None;
}

/// Mists keeps the position on the one map that this override names.
#[cfg(not(client_map_tables))]
fn set_position(sim: &mut SimState, row: &Assignment, place: &WorldPlace) {
    let (x, y) = super::world_position::map_position(row, place.world);
    sim.player_map_position = (x.into(), y.into());
    sim.quest_log_selected_map_id = Some(row.ui_map.into());
}
