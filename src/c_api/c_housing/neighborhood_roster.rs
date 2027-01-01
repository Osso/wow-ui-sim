use crate::c_api::scenario_observations::bulletin;
use crate::c_api::scenario_observations::bulletin::RESIDENT_MANAGER;
use crate::c_api::scenario_observations::bulletin::RESIDENT_OWNER;
use crate::lua_api::methods::borrow_state_mut;
use rilua::LuaResult;
use rilua::vm::state::LuaState;
pub(super) use sim_base::c_api::c_housing::neighborhood_roster::RosterChange;
use sim_housing::c_api::c_housing::neighborhood_roster::follow_own_type;
pub(super) use sim_housing::c_api::c_housing::neighborhood_roster::register;

/// INFERRED: each accepted request is followed by the roster event that shows its change.
/// The new owner accepts the transfer, and the old one becomes a manager (stock dialog text).
pub(super) fn complete(state: &mut LuaState, change: RosterChange) -> LuaResult<()> {
    match change {
        RosterChange::Evict(plot) => complete_eviction(state, plot),
        RosterChange::SetType(player, resident_type) => {
            if !bulletin::set_resident_type(state, &player, resident_type)? {
                return Ok(());
            }
            follow_own_type(state, &player, resident_type)?;
            bulletin::publish_member_type(state, &player, resident_type)
        }
        RosterChange::TransferOwnership(player) => complete_transfer(state, &player),
    }
}

fn complete_eviction(state: &mut LuaState, plot: i32) -> LuaResult<()> {
    if !bulletin::remove_resident_of_plot(state, plot)? {
        return Ok(());
    }
    borrow_state_mut(state)?
        .housing
        .neighborhood
        .vacate_plot(plot);
    bulletin::publish_roster(state)
}

fn complete_transfer(state: &mut LuaState, player: &str) -> LuaResult<()> {
    let Some(previous) = bulletin::transfer_ownership(state, player)? else {
        return Ok(());
    };
    for owner in &previous {
        follow_own_type(state, owner, RESIDENT_MANAGER)?;
    }
    follow_own_type(state, player, RESIDENT_OWNER)?;
    bulletin::publish_statuses(state)
}
