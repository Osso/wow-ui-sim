//! A mission with the followers that are assigned to it.

use super::encounters::encounters;
use crate::c_api::c_garrison_followers::identity::row;
use crate::c_api::c_garrison_followers::model::{FollowerRow, OwnedFollower};
use crate::c_api::c_garrison_mission_lists::GarrisonMission;
use crate::c_api::garrison_catalogue;
use crate::lua_api::methods::borrow_state;
use crate::lua_bridge::FromStack;
use rilua::LuaResult;
use rilua::vm::state::LuaState;
use sim_data::garrison_followers::FollowerType;
use sim_data::garrison_missions::{Mechanic, Mission};

pub(super) struct Party {
    pub mission: GarrisonMission,
    pub row: &'static Mission,
    pub follower_type: &'static FollowerType,
    pub followers: Vec<(FollowerRow, OwnedFollower)>,
}

impl Party {
    /// `None` when the player does not have the mission or no row describes it.
    pub fn find(state: &LuaState, mission_id: u32) -> LuaResult<Option<Self>> {
        let Some((mission, assigned)) = mission_and_followers(state, mission_id)? else {
            return Ok(None);
        };
        let rows = garrison_catalogue::missions().zip(garrison_catalogue::followers());
        let Some((mission_row, follower_type)) = rows.and_then(|(missions, followers)| {
            let row = missions.missions.get(&mission_id)?;
            Some((
                row,
                followers.follower_types.get(&mission.follower_type_id)?,
            ))
        }) else {
            return Ok(None);
        };
        let mut followers = Vec::new();
        for follower in assigned {
            if let Some(of) = row(state, follower.follower_id)? {
                followers.push((of, follower));
            }
        }
        Ok(Some(Self {
            mission,
            row: mission_row,
            follower_type,
            followers,
        }))
    }

    /// The followers that the player chose satisfy what the row of the mission asks for.
    /// INFERRED: a mission names single followers, and each one must come.
    pub fn has_required_followers(&self) -> bool {
        let required = required_followers(self.mission.mission_id);
        required.iter().all(|id| {
            let mut own = self.followers.iter();
            own.any(|(of, _)| of.id == *id)
        })
    }

    pub fn max_followers(&self) -> u32 {
        self.mission.max_followers.unwrap_or(self.row.max_followers)
    }

    pub fn level(&self) -> u32 {
        self.mission.level
    }

    /// The mechanics of all enemies.
    pub fn mechanics(&self) -> impl Iterator<Item = &'static Mechanic> {
        encounters(self.mission.mission_id)
            .into_iter()
            .flat_map(|encounter| encounter.mechanics())
    }

    pub fn has_mechanic(&self, mechanic_type: u32) -> bool {
        self.row.environment_mechanic_type == mechanic_type
            || self
                .mechanics()
                .any(|mechanic| mechanic.mechanic_type == mechanic_type)
    }
}

fn mission_and_followers(
    state: &LuaState,
    mission_id: u32,
) -> LuaResult<Option<(GarrisonMission, Vec<OwnedFollower>)>> {
    let sim = borrow_state(state)?;
    let Some(mission) = sim.garrison_mission_lists.mission(mission_id).cloned() else {
        return Ok(None);
    };
    let assigned = sim.garrison_followers.on_mission(mission_id);
    let mut assigned: Vec<_> = assigned.cloned().collect();
    assigned.sort_by_key(|follower| follower.mission.map(|place| place.order));
    Ok(Some((mission, assigned)))
}

/// The `GarrFollower` IDs that a mission names.
pub(super) fn required_followers(mission_id: u32) -> Vec<u32> {
    let rows = garrison_catalogue::missions().into_iter();
    let links = rows.flat_map(|rows| &rows.mission_followers);
    let of_mission = links.filter(|link| link.mission_id == mission_id);
    of_mission
        .map(|link| link.follower_id)
        .filter(|id| *id != 0)
        .collect()
}

/// Calls `push` with the mission of argument 1; no values without it.
pub(super) fn with_party(
    state: &mut LuaState,
    push: impl FnOnce(&mut LuaState, &Party) -> LuaResult<u32>,
) -> LuaResult<u32> {
    let id = u32::from_stack(state, 1)?;
    match Party::find(state, id)? {
        Some(party) => push(state, &party),
        None => Ok(0),
    }
}
