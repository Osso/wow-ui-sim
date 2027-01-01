use crate::lua_api::methods::borrow_state;
use rilua::LuaResult;
use rilua::vm::state::LuaState;

#[cfg(classic_client_api)]
pub mod arrival;
pub mod assignment_choice;
#[cfg(not(feature = "client-wrath"))]
mod assignment_rects;
pub mod assignments;
pub mod highlights;
#[cfg(client_map_tables)]
pub mod player_position;
#[cfg(client_map_tables)]
pub use player_position::PlayerWorldPosition;
pub mod world_position;
#[cfg(classic_client_api)]
pub use arrival::WorldPlace;

/// Explicit normalized position associated with one UI map.
#[derive(Clone, Copy, Debug)]
pub struct UnitMapPosition {
    pub ui_map_id: i32,
    pub position: (f64, f64),
}

/// Session-only waypoint state; account/character ownership and persistence are UNKNOWN.
#[derive(Clone, Copy, Debug)]
pub struct UserWaypoint {
    pub ui_map_id: i32,
    pub x: f64,
    pub y: f64,
    pub z: Option<f64>,
}

impl UserWaypoint {
    pub fn is_valid(&self) -> bool {
        self.ui_map_id != 0 && is_normalized_coordinate(self.x) && is_normalized_coordinate(self.y)
    }
}

fn is_normalized_coordinate(value: f64) -> bool {
    value.is_finite() && (0.0..=1.0).contains(&value)
}

pub const DEFAULT_PLAYER_MAP_ID: i32 = if cfg!(feature = "client-wowforever") {
    1436 // Westfall
} else if crate::client_profile::ACTIVE.is_vanilla_client() {
    1429 // Elwynn Forest
} else if cfg!(feature = "client-mists") {
    37 // Elwynn Forest
} else {
    2248 // Isle of Dorn
};

/// Start position on the default map: Goldshire (INFERRED from the example quests), Sentinel
/// Hill or The Forgegrounds in Dornogal. `tools/gen_areas.py` has the same positions.
pub(crate) const DEFAULT_PLAYER_MAP_POSITION: (f64, f64) =
    if crate::client_profile::ACTIVE.starts_in_elwynn_forest() {
        (0.42, 0.65)
    } else if cfg!(feature = "client-wowforever") {
        (0.533, 0.493)
    } else if cfg!(feature = "retail-12-1-5") {
        (0.497, 0.472)
    } else {
        (0.5, 0.5)
    };

/// The world map and the world position of the start position.
#[cfg(not(feature = "client-wrath"))]
pub(crate) fn start_world_position() -> Option<(i32, (f32, f32))> {
    let position = assignment_choice::single(DEFAULT_PLAYER_MAP_POSITION);
    world_position::on_world_map(DEFAULT_PLAYER_MAP_ID, position)
}

pub fn best_map_for_player(state: &LuaState) -> LuaResult<f64> {
    Ok(best_player_map(&*borrow_state(state)?))
}

pub fn best_player_map(sim: &crate::lua_api::SimState) -> f64 {
    #[cfg(client_map_tables)]
    let default = sim.player_world_position.ui_map;
    #[cfg(not(client_map_tables))]
    let default = DEFAULT_PLAYER_MAP_ID;
    sim.quest_log_selected_map_id.unwrap_or(f64::from(default))
}
