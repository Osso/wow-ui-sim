//! Puts a follower on a mission that has not started, and takes it away again.

use super::party::Party;
use crate::c_api::c_garrison_followers::identity::{FollowerKey, owned};
use crate::c_api::c_garrison_followers::model::{MissionPlace, OwnedFollower};
use crate::c_api::c_garrison_followers::requests::{change, list_changed};
use crate::lua_bridge::FromStack;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

type Arguments = (u32, FollowerKey, Option<u32>);

/// `AddFollowerToMission(missionID, followerID [, boardIndex])`: whether the follower went.
pub(in crate::c_api) fn add_follower(state: &mut LuaState) -> LuaResult<u32> {
    let (mission_id, key, board_index) = Arguments::from_stack(state, 1)?;
    let added = match key {
        FollowerKey::Owned(id) => add(state, mission_id, id, board_index)?,
        FollowerKey::Row(_) => false,
    };
    state.push(Val::Bool(added));
    Ok(1)
}

fn add(
    state: &mut LuaState,
    mission_id: u32,
    follower_id: u64,
    board_index: Option<u32>,
) -> LuaResult<bool> {
    let Some((of, follower)) = owned(state, follower_id)? else {
        return Ok(false);
    };
    let Some(party) = Party::find(state, mission_id)? else {
        return Ok(false);
    };
    let follower_type = of.row.follower_type;
    let fits = follower_type == party.mission.follower_type_id && party.takes_another();
    if !fits || !is_free(&follower) {
        return Ok(false);
    }
    let places = party.followers.iter().filter_map(|(_, own)| own.mission);
    let place = MissionPlace {
        mission_id,
        order: places.map(|place| place.order + 1).max().unwrap_or(0),
        board_index,
    };
    change(state, follower_id, |own| own.mission = Some(place))?;
    list_changed(state, follower_type)?;
    Ok(true)
}

impl Party {
    fn takes_another(&self) -> bool {
        self.mission.is_offered() && self.followers.len() < self.max_followers() as usize
    }
}

/// INFERRED: a follower that works, rests or is away on another mission does not go.
fn is_free(follower: &OwnedFollower) -> bool {
    let is_busy = follower.mission.is_some() || follower.plot_id.is_some();
    !is_busy && !follower.is_inactive && !follower.is_exhausted
}

/// `RemoveFollowerFromMission(missionID, followerID [, boardIndex])`. INFERRED: a follower on a
/// started mission stays.
pub(in crate::c_api) fn remove_follower(state: &mut LuaState) -> LuaResult<u32> {
    let (mission_id, key, _) = Arguments::from_stack(state, 1)?;
    let FollowerKey::Owned(follower_id) = key else {
        return Ok(0);
    };
    let assigned = owned(state, follower_id)?.filter(|(_, own)| own.is_assigned_to(mission_id));
    let (Some((of, _)), Some(party)) = (assigned, Party::find(state, mission_id)?) else {
        return Ok(0);
    };
    if party.mission.is_offered() {
        change(state, follower_id, |own| own.mission = None)?;
        list_changed(state, of.row.follower_type)?;
    }
    Ok(0)
}
